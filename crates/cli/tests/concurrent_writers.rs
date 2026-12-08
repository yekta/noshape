//! Several `noshape-cli mcp` servers editing one document at once, killed mid-batch (lead 12-08: a user's document
//! was corrupt after an MCP session ended mid-batch beside others): every edit a server confirmed is in the file
//! afterwards and the file is intact.

use std::collections::BTreeSet;
use std::io::{BufRead, BufReader, Write};
use std::process::{Child, Command, Stdio};
use std::thread::JoinHandle;
use std::time::{Duration, Instant};

const EDITS: usize = 15;

fn call(tool: &str, args: &str) -> serde_json::Value {
    let out = Command::new(env!("CARGO_BIN_EXE_noshape-cli")).args(["call", tool, args]).output().expect("run noshape-cli");
    assert!(out.status.success(), "{tool}: {} {}", String::from_utf8_lossy(&out.stdout), String::from_utf8_lossy(&out.stderr));
    serde_json::from_slice(&out.stdout).expect("JSON reply")
}

fn request(id: usize, tool: &str, args: serde_json::Value) -> String {
    serde_json::json!({ "jsonrpc": "2.0", "id": id, "method": "tools/call", "params": { "name": tool, "arguments": args } }).to_string() + "\n"
}

/// A server sent `document_open` and `EDITS` tab_creates at once: the server, a thread reading its replies (the
/// names it confirmed), and a signal per reply.
fn server(path: &str, round: usize, k: usize) -> (Child, JoinHandle<BTreeSet<String>>, std::sync::mpsc::Receiver<()>) {
    let mut child = Command::new(env!("CARGO_BIN_EXE_noshape-cli")).arg("mcp").stdin(Stdio::piped()).stdout(Stdio::piped()).stderr(Stdio::null()).spawn().expect("run noshape-cli mcp");
    let mut lines = request(0, "document_open", serde_json::json!({ "path": path }));
    for j in 0..EDITS {
        lines += &request(j + 1, "tab_create", serde_json::json!({ "kind": "partstudio", "name": name(round, k, j) }));
    }
    child.stdin.as_mut().unwrap().write_all(lines.as_bytes()).unwrap();
    let stdout = child.stdout.take().unwrap();
    let (tx, rx) = std::sync::mpsc::channel();
    let reader = std::thread::spawn(move || {
        let mut confirmed = BTreeSet::new();
        for line in BufReader::new(stdout).lines().map_while(Result::ok) {
            let _ = tx.send(());
            if line.contains("\"isError\":true") {
                continue;
            }
            confirmed.extend((0..EDITS).map(|j| name(round, k, j)).filter(|n| line.contains(n.as_str())));
        }
        confirmed
    });
    (child, reader, rx)
}

fn name(round: usize, k: usize, j: usize) -> String {
    format!("R{round}S{k}E{j:02}")
}

fn wait(child: &mut Child, what: &str) {
    let start = Instant::now();
    while child.try_wait().unwrap().is_none() {
        assert!(start.elapsed() < Duration::from_secs(120), "{what} still running 120 s later");
        std::thread::sleep(Duration::from_millis(20));
    }
}

#[test]
fn servers_killed_mid_batch_lose_no_confirmed_edit_and_leave_an_intact_file() {
    let dir = std::env::temp_dir().join(format!("noshape-cli-concurrent-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    let path = dir.join("Shared.noshape");
    let path = path.to_str().unwrap();
    call("document_create", &serde_json::json!({ "path": path }).to_string());
    let mut confirmed = BTreeSet::new();
    let mut tabs = 0;
    for round in 0..3 {
        let mut servers: Vec<_> = (0..3).map(|k| server(path, round, k)).collect();
        // One server is killed after a few of its edits replied, one sees its stdin close after that, one after
        // sending its batch (it finishes the batch and exits).
        drop(servers[2].0.stdin.take());
        for _ in 0..4 {
            servers[0].2.recv_timeout(Duration::from_secs(120)).expect("a reply from the first server");
        }
        servers[0].0.kill().unwrap();
        drop(servers[1].0.stdin.take());
        for (k, (mut child, reader, _)) in servers.into_iter().enumerate() {
            wait(&mut child, &format!("round {round} server {k}"));
            confirmed.extend(reader.join().unwrap());
        }
        let opened = call("document_open", &serde_json::json!({ "path": path }).to_string());
        let names: BTreeSet<String> = opened["tabs"].as_array().unwrap().iter().filter_map(|t| t["name"].as_str().map(str::to_string)).collect();
        let lost: Vec<_> = confirmed.difference(&names).collect();
        assert!(lost.is_empty(), "round {round}: confirmed edits missing from the file: {lost:?}");
        assert!(names.len() >= tabs, "round {round}: tabs went from {tabs} to {}", names.len());
        tabs = names.len();
        let db = rusqlite::Connection::open(path).unwrap();
        let check: String = db.query_row("PRAGMA integrity_check", [], |r| r.get(0)).unwrap();
        assert_eq!(check, "ok", "round {round}");
    }
    assert!(confirmed.len() > 3 * 2 * EDITS, "only {} edits confirmed", confirmed.len());
    let _ = std::fs::remove_dir_all(&dir);
}
