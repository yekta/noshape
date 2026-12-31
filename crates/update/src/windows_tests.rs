//! The Windows helper's portable swap while copies of noshape run.

use super::*;
use std::io::{BufRead, BufReader};
use std::process::Child;
use std::time::{Duration, Instant};

/// Not a check: the program the test below runs as noshape. It says that it runs, then waits for its input to end.
#[test]
fn stand_in() {
    if std::env::var_os("NOSHAPE_STAND_IN").is_none() {
        return;
    }
    println!("\nrunning");
    std::io::stdin().read_line(&mut String::new()).unwrap();
}

fn started(program: &Path) -> Child {
    let mut c = Command::new(program).args(["--exact", "windows_tests::stand_in", "--nocapture"]).env("NOSHAPE_STAND_IN", "1").stdin(Stdio::piped()).stdout(Stdio::piped()).spawn().unwrap();
    let mut said = BufReader::new(c.stdout.take().unwrap());
    assert!((&mut said).lines().any(|l| l.unwrap() == "running"), "{} didn't start", program.display());
    // Read to its end: after 60 s the test runner says that the test still runs, and ends when nobody reads that.
    std::thread::spawn(move || std::io::copy(&mut said, &mut std::io::sink()));
    c
}

/// Copies started before the helper and just before each file is replaced are closed and the files replaced; a noshape
/// in another folder stays.
#[test]
fn the_portable_swap_closes_a_copy_started_meanwhile() {
    // Without the short names (RUNNER~1) a process's own path doesn't have.
    let temp = std::env::temp_dir().canonicalize().unwrap();
    let home = PathBuf::from(temp.to_str().unwrap().trim_start_matches(r"\\?\")).join(format!("noshape-windows-helper-{}", std::process::id()));
    let (dir, new, elsewhere) = (home.join("app"), home.join("cache").join("new"), home.join("other"));
    for d in [&dir, &new, &elsewhere] {
        std::fs::create_dir_all(d).unwrap();
    }
    let own = std::fs::read(std::env::current_exe().unwrap()).unwrap();
    let newer = [&own[..], b"new"].concat();
    let names = ["noshape.com", "noshape.exe"];
    for name in names {
        std::fs::write(dir.join(name), &own).unwrap();
        std::fs::write(new.join(name), &newer).unwrap();
    }
    std::fs::write(elsewhere.join("noshape.exe"), &own).unwrap();
    // The first copy of each file waits until the test has started that file once more.
    let stubs = r#"$script:asked = @()
function Copy-Item($from, $to) {
  if ($script:asked -notcontains $to) {
    $script:asked += $to
    Set-Content "$to.asked" ''
    while (-not (Test-Path "$to.go")) { Start-Sleep -Milliseconds 20 }
  }
  Microsoft.PowerShell.Management\Copy-Item $from $to -Force -ErrorAction Stop
}
function Start-Process($FilePath, $ArgumentList) { Set-Content (Join-Path (Split-Path $Payload) 'opened') "$ArgumentList" }
function Log($m) {"#;
    assert_eq!(WINDOWS_HELPER.matches("function Log($m) {").count(), 1);
    let script = home.join("cache").join("update-helper.ps1");
    std::fs::write(&script, WINDOWS_HELPER.replace("function Log($m) {", stubs)).unwrap();

    let mut old = vec![started(&dir.join("noshape.exe"))];
    let mut other = started(&elsewhere.join("noshape.exe"));
    let mut app = Command::new("cmd").args(["/c", "exit"]).spawn().unwrap();
    let app_id = app.id().to_string();
    app.wait().unwrap();
    let mut helper = quiet(r"WindowsPowerShell\v1.0\powershell.exe");
    helper.args(["-NoProfile", "-NonInteractive", "-ExecutionPolicy", "Bypass", "-File"]).arg(&script).arg(app_id).arg("portable").arg(dir.join("noshape.exe")).arg(&new).arg(home.join("reopen.json")).arg("9.9.9");
    let mut helper = helper.spawn().unwrap();
    // Only against a hang: 3 s as a rule, 53 s once on a CI machine.
    let limit = Instant::now() + Duration::from_secs(180);
    let mut asked = 0;
    let done = loop {
        for name in names {
            let go = dir.join(format!("{name}.go"));
            if dir.join(format!("{name}.asked")).exists() && !go.exists() {
                old.push(started(&dir.join(name)));
                std::fs::write(go, "").unwrap();
                asked += 1;
            }
        }
        if let Some(done) = helper.try_wait().unwrap() {
            break done;
        }
        if Instant::now() > limit {
            helper.kill().unwrap();
            break helper.wait().unwrap();
        }
        std::thread::sleep(Duration::from_millis(20));
    };

    let log = std::fs::read_to_string(home.join("cache").join("update-helper.log")).unwrap_or_default();
    let closed = old.iter().filter(|c| log.contains(&format!("({})", c.id()))).count();
    let stayed = other.try_wait().unwrap().is_none();
    for c in old.iter_mut().chain([&mut other]) {
        // Those still running, so that a failed test leaves none behind.
        let _ = c.kill();
        c.wait().unwrap();
    }
    assert!(done.success() && log.contains("helper: swapped"), "{log}");
    assert_eq!((asked, closed), (2, 3), "{log}");
    assert!(names.iter().all(|n| std::fs::read(dir.join(n)).unwrap() == newer), "{log}");
    assert!(stayed, "a noshape elsewhere stays\n{log}");
    let opened = std::fs::read_to_string(home.join("cache").join("opened")).unwrap();
    assert!(opened.contains("--reopen") && !opened.contains("--update-failed"), "{opened}");
    std::fs::remove_dir_all(home).unwrap();
}
