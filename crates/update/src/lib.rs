//! In-app updates (docs/handoff/cliapp.md "In-app updates"): the release feed (GitHub's `releases/latest`, polled with
//! an ETag so an unchanged answer costs nothing against the 60-an-hour limit), the download of this install's asset,
//! its verification (the release's SHA256SUMS signed keyless with Sigstore by release.yml run for that release's tag,
//! checked by [`sigstore`], then the file's line in it; on macOS also the new app's Developer ID signature: anything
//! else is refused), unpacking it, and the helper that swaps the install once the app has quit and opens the new
//! version with the same documents. No GUI here: the app (crates/app `updates`) drives it and draws the banner.

mod leftovers;
pub mod sigstore;

pub use leftovers::remove_old;

use serde::{Deserialize, Serialize};
use serde_json::Value;
use sha2::{Digest, Sha256};
use std::fs::File;
use std::io::{Read, Write};
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::sync::Arc;
use std::time::Duration;

/// Who signs a release: release.yml run for a `v…` tag of this repository (GitHub's OIDC identity in the Fulcio
/// certificate; the tag is appended).
pub const RELEASE_SIGNER: &str = "https://github.com/yekta/noshape/.github/workflows/release.yml@refs/tags/";

/// The Sigstore bundle over SHA256SUMS that every release carries.
pub const SUMS_BUNDLE: &str = "SHA256SUMS.sigstore.json";

/// The Apple team whose Developer ID must have signed a macOS update.
pub const APPLE_TEAM: &str = "44R7KF7645";

/// The identity `release`'s SHA256SUMS must be signed by: release.yml for exactly its tag (`v` and a release
/// version). A build that isn't a release ("0.0.0-…", a dry run) may be given another in NOSHAPE_UPDATE_TEST_IDENTITY
/// (release.yml's update test, signed by its run on a branch); a release never takes one.
pub fn signer(current: &str, release: &Release) -> Result<String, String> {
    if !is_release(current)
        && let Ok(id) = std::env::var("NOSHAPE_UPDATE_TEST_IDENTITY")
        && !id.trim().is_empty()
    {
        return Ok(id.trim().to_string());
    }
    match release.tag.strip_prefix('v') {
        Some(v) if is_release(v) => Ok(format!("{RELEASE_SIGNER}{}", release.tag)),
        _ => Err(format!("{} isn't a release tag", release.tag)),
    }
}

/// The newest release (prereleases and drafts aren't "latest").
pub const LATEST: &str = "https://api.github.com/repos/yekta/noshape/releases/latest";

// ------------------------------------------------------------------ the feed

/// A release as the app needs it.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Release {
    pub tag: String,
    /// The release notes (Markdown).
    pub notes: String,
    /// The release's page.
    pub page: String,
    pub assets: Vec<Asset>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Asset {
    pub name: String,
    pub url: String,
    pub size: u64,
}

impl Release {
    /// From GitHub's release JSON.
    pub fn from_github(v: &Value) -> Result<Release, String> {
        let tag = v["tag_name"].as_str().ok_or("the release has no tag")?.to_string();
        let assets = v["assets"].as_array().map(|a| a.iter().filter_map(|a| Some(Asset { name: a["name"].as_str()?.into(), url: a["browser_download_url"].as_str()?.into(), size: a["size"].as_u64().unwrap_or(0) })).collect()).unwrap_or_default();
        Ok(Release { tag, notes: v["body"].as_str().unwrap_or("").into(), page: v["html_url"].as_str().unwrap_or("").into(), assets })
    }

    /// A release known by its tag alone (the API limited): every install's asset and the signed checksums at
    /// GitHub's download URLs (`<downloads>/<tag>/<name>`; their sizes come with the download), its page by the
    /// latest `page`'s sibling `…/releases/tag/<tag>`, no notes.
    pub fn from_tag(tag: &str, page: &str, downloads: &str) -> Release {
        let version = tag.trim_start_matches('v');
        let names = Kind::installs().into_iter().filter_map(|k| k.asset_name(version)).chain(["SHA256SUMS".to_string(), SUMS_BUNDLE.to_string()]);
        let assets = names.map(|name| Asset { url: format!("{downloads}/{tag}/{name}"), name, size: 0 }).collect();
        let page = format!("{}/tag/{tag}", page.trim_end_matches("/latest"));
        Release { tag: tag.into(), notes: String::new(), page, assets }
    }

    /// "0.4.21" for tag "v0.4.21".
    pub fn version(&self) -> &str {
        self.tag.trim_start_matches('v')
    }

    pub fn asset(&self, name: &str) -> Option<&Asset> {
        self.assets.iter().find(|a| a.name == name)
    }
}

/// Whether `version` is a release's ("0.4.21"), not a dev or dry-run build's ("0.0.0-dev", "0.0.0-1a2b3c4").
pub fn is_release(version: &str) -> bool {
    semver::Version::parse(version).is_ok_and(|v| v.pre.is_empty())
}

/// Whether `release` is newer than `current`. A dev or prerelease build ("0.0.0-dev", "0.0.0-1a2b3c4") never
/// updates: it isn't a release.
pub fn is_newer(current: &str, release: &Release) -> bool {
    match (semver::Version::parse(current), semver::Version::parse(release.version())) {
        (Ok(c), Ok(r)) => c.pre.is_empty() && r.pre.is_empty() && r > c,
        _ => false,
    }
}

/// What the feed said last (kept on disk, so a restart asks with the ETag too).
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct FeedCache {
    pub url: String,
    pub etag: Option<String>,
    pub release: Option<Release>,
}

#[derive(Clone, Debug, PartialEq)]
pub enum Fetched {
    Release(Release),
    /// GitHub's limit for this address: ask again after this long.
    RateLimited(Duration),
}

fn agent(read_timeout: Duration) -> ureq::Agent {
    agent_with(read_timeout, 10)
}

fn agent_with(read_timeout: Duration, max_redirects: u32) -> ureq::Agent {
    ureq::Agent::config_builder()
        .http_status_as_error(false)
        .max_redirects(max_redirects)
        .timeout_connect(Some(Duration::from_secs(20)))
        .timeout_recv_response(Some(Duration::from_secs(30)))
        .timeout_per_read(Some(read_timeout))
        .user_agent(format!("noshape-updater/{}", env!("CARGO_PKG_VERSION")))
        .build()
        .into()
}

/// Ask the feed `url` for its release. GitHub's `releases/latest` API feed is asked through the release page's
/// redirect first ([`fetch_latest`]): the API allows 60 requests an hour per address, which a shared address (an
/// office, a CI runner) spends for everyone behind it.
pub fn fetch(url: &str, cache: &mut FeedCache) -> Result<Fetched, String> {
    match github_pages(url) {
        Some((page, downloads)) => fetch_latest(url, &page, &downloads, cache),
        None => fetch_api(url, cache),
    }
}

/// For the API feed `https://api.github.com/repos/<owner>/<repo>/releases/latest`: its release page
/// `https://github.com/<owner>/<repo>/releases/latest` and the assets' download root
/// `https://github.com/<owner>/<repo>/releases/download`.
pub fn github_pages(url: &str) -> Option<(String, String)> {
    let repo = url.strip_prefix("https://api.github.com/repos/")?.strip_suffix("/releases/latest")?;
    (repo.split('/').count() == 2).then(|| (format!("https://github.com/{repo}/releases/latest"), format!("https://github.com/{repo}/releases/download")))
}

/// The newest release by the tag the release `page` redirects to (`…/releases/tag/<tag>`), which isn't held to the
/// API's limit. The same tag as the cached release: that release, no API request. A new tag: the API `url` for its
/// notes and assets; limited or failing, the release from its tag alone ([`Release::from_tag`]), its assets under
/// `downloads`. No tag from the page: the API as before.
pub fn fetch_latest(url: &str, page: &str, downloads: &str, cache: &mut FeedCache) -> Result<Fetched, String> {
    let Ok(tag) = latest_tag(page) else { return fetch_api(url, cache) };
    if cache.url == url
        && let Some(r) = cache.release.as_ref().filter(|r| r.tag == tag)
    {
        return Ok(Fetched::Release(r.clone()));
    }
    match fetch_api(url, cache) {
        Ok(Fetched::Release(r)) if r.tag == tag => Ok(Fetched::Release(r)),
        _ => Ok(Fetched::Release(Release::from_tag(&tag, page, downloads))),
    }
}

/// The tag a `releases/latest` page redirects to.
fn latest_tag(page: &str) -> Result<String, String> {
    let resp = agent_with(Duration::from_secs(30), 0).head(page).call().map_err(|e| format!("{page}: {e}"))?;
    let location = resp.headers().get("location").and_then(|v| v.to_str().ok()).ok_or_else(|| format!("{page}: HTTP {} without a redirect", resp.status().as_u16()))?;
    let tag = location.split_once("/releases/tag/").map(|(_, t)| t.trim_end_matches('/')).unwrap_or("");
    if tag.is_empty() || tag.contains('/') {
        return Err(format!("{page}: redirected to {location}"));
    }
    Ok(tag.to_string())
}

/// Ask the API feed `url` for its release, with the ETag of the last answer: unchanged ("304 Not Modified", which
/// GitHub doesn't count against the limit) gives the cached release.
fn fetch_api(url: &str, cache: &mut FeedCache) -> Result<Fetched, String> {
    if cache.url != url {
        *cache = FeedCache { url: url.into(), ..Default::default() };
    }
    let mut req = agent(Duration::from_secs(30)).get(url).header("Accept", "application/vnd.github+json").header("X-GitHub-Api-Version", "2022-11-28");
    if let (Some(etag), Some(_)) = (&cache.etag, &cache.release) {
        req = req.header("If-None-Match", etag);
    }
    let mut resp = req.call().map_err(|e| format!("{url}: {e}"))?;
    let status = resp.status().as_u16();
    let header = |k: &str| resp.headers().get(k).and_then(|v| v.to_str().ok()).map(str::to_string);
    match status {
        304 => cache.release.clone().map(Fetched::Release).ok_or_else(|| "304 without a cached release".into()),
        200 => {
            let etag = header("etag");
            let text = resp.body_mut().read_to_string().map_err(|e| format!("{url}: {e}"))?;
            let v: Value = serde_json::from_str(&text).map_err(|e| format!("{url}: not JSON: {e}"))?;
            let release = Release::from_github(&v)?;
            cache.etag = etag;
            cache.release = Some(release.clone());
            Ok(Fetched::Release(release))
        }
        403 | 429 => {
            let now = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.as_secs()).unwrap_or(0);
            let wait = header("retry-after").and_then(|s| s.parse::<u64>().ok()).or_else(|| header("x-ratelimit-reset").and_then(|s| s.parse::<u64>().ok()).map(|t| t.saturating_sub(now))).unwrap_or(3600);
            Ok(Fetched::RateLimited(Duration::from_secs(wait.clamp(60, 3600))))
        }
        s => Err(format!("{url}: HTTP {s}")),
    }
}

// --------------------------------------------------------- this install

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Os {
    Mac,
    Windows,
    Linux,
}

impl Os {
    pub fn current() -> Os {
        if cfg!(target_os = "macos") {
            Os::Mac
        } else if cfg!(windows) {
            Os::Windows
        } else {
            Os::Linux
        }
    }
}

/// How this copy of noshape was installed, which says which asset updates it and how.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Kind {
    /// noshape.app (the dmg): the bundle is swapped.
    MacBundle { bundle: PathBuf },
    /// The installer's (Program Files): the new installer runs silently.
    WindowsInstalled { exe: PathBuf },
    /// The portable zip: the exe (and noshape.com) are swapped in place.
    WindowsPortable { exe: PathBuf },
    /// The tar.gz's install.sh: the binary is swapped.
    LinuxTar { bin: PathBuf },
    /// The .deb: installed with pkexec (or downloaded by hand when there is none).
    LinuxDeb { bin: PathBuf },
    /// No update path (the reason).
    Unsupported(String),
}

/// The kind of the install whose executable is `exe` (links resolved).
pub fn kind_of(exe: &Path, os: Os) -> Kind {
    let s = exe.to_string_lossy();
    match os {
        Os::Mac => match exe.ancestors().nth(3) {
            Some(b) if s.contains(".app/Contents/MacOS/") && b.extension().is_some_and(|e| e == "app") => {
                if cfg!(target_arch = "aarch64") { Kind::MacBundle { bundle: b.to_path_buf() } } else { Kind::Unsupported("releases are for Apple silicon".into()) }
            }
            _ => Kind::Unsupported("not an app bundle (a build from source)".into()),
        },
        Os::Windows => {
            let dir = exe.parent().unwrap_or(Path::new(""));
            if dir.join("unins000.exe").is_file() { Kind::WindowsInstalled { exe: exe.into() } } else { Kind::WindowsPortable { exe: exe.into() } }
        }
        Os::Linux => {
            if exe == Path::new("/usr/bin/noshape") {
                Kind::LinuxDeb { bin: exe.into() }
            } else if exe.parent().and_then(Path::file_name).is_some_and(|d| d == "debug" || d == "release") {
                // cargo's target/debug or target/release (any target dir).
                Kind::Unsupported("a build from source".into())
            } else {
                Kind::LinuxTar { bin: exe.into() }
            }
        }
    }
}

pub fn current_kind() -> Kind {
    match std::env::current_exe().and_then(|p| p.canonicalize()) {
        Ok(exe) => kind_of(&plain_path(exe), Os::current()),
        Err(e) => Kind::Unsupported(format!("couldn't tell where this program is: {e}")),
    }
}

impl Kind {
    /// One of each kind that has an update, its place left open.
    fn installs() -> [Kind; 5] {
        let place = PathBuf::new;
        [Kind::MacBundle { bundle: place() }, Kind::WindowsInstalled { exe: place() }, Kind::WindowsPortable { exe: place() }, Kind::LinuxTar { bin: place() }, Kind::LinuxDeb { bin: place() }]
    }

    /// The release asset that updates this install.
    pub fn asset_name(&self, version: &str) -> Option<String> {
        Some(match self {
            Kind::MacBundle { .. } => format!("noshape-{version}-macos-arm64.app.zip"),
            Kind::WindowsInstalled { .. } => format!("noshape-{version}-windows-x86_64-setup.exe"),
            Kind::WindowsPortable { .. } => format!("noshape-{version}-windows-x86_64.zip"),
            Kind::LinuxTar { .. } => format!("noshape-{version}-linux-x86_64.tar.gz"),
            Kind::LinuxDeb { .. } => format!("noshape-{version}-linux-x86_64.deb"),
            Kind::Unsupported(_) => return None,
        })
    }

    /// Whether the app can apply the update itself (else: a link to download it).
    pub fn can_apply(&self) -> bool {
        match self {
            Kind::LinuxDeb { .. } => on_path("pkexec"),
            Kind::Unsupported(_) => false,
            _ => true,
        }
    }
}

/// Windows' canonical paths are verbatim (`\\?\D:\…`), which Windows PowerShell's file commands don't take: the
/// plain `D:\…` form (a network path `\\?\UNC\…` is left as it is).
pub fn plain_path(p: PathBuf) -> PathBuf {
    match p.to_str().and_then(|s| s.strip_prefix(r"\\?\")) {
        Some(rest) if !rest.starts_with("UNC\\") && rest.as_bytes().get(1) == Some(&b':') => PathBuf::from(rest),
        _ => p,
    }
}

fn on_path(name: &str) -> bool {
    std::env::var_os("PATH").is_some_and(|p| std::env::split_paths(&p).any(|d| d.join(name).is_file()))
}

// ------------------------------------------------- download and verify

/// The lines of a SHA256SUMS file: (sha256 hex, file name).
pub fn parse_sums(text: &str) -> Vec<(String, String)> {
    text.lines().filter_map(|l| {
        let (h, n) = l.split_once(char::is_whitespace)?;
        Some((h.to_ascii_lowercase(), n.trim_start().trim_start_matches('*').to_string()))
    }).collect()
}

/// The SHA-256 (hex) of the file at `path`.
pub fn sha256_file(path: &Path) -> Result<String, String> {
    let mut f = std::fs::File::open(path).map_err(|e| format!("{}: {e}", path.display()))?;
    let (mut sha, mut buf) = (Sha256::new(), vec![0u8; 1 << 16]);
    loop {
        let n = f.read(&mut buf).map_err(|e| format!("{}: {e}", path.display()))?;
        if n == 0 {
            return Ok(sha.finalize().iter().map(|b| format!("{b:02x}")).collect());
        }
        sha.update(&buf[..n]);
    }
}

/// SHA256SUMS (`sums`) and its Sigstore bundle verified for `signer`: the checksum it gives `name`.
pub fn signed_checksum(sums: &str, bundle: &[u8], signer: &str, name: &str) -> Result<String, String> {
    sigstore::verify_bundle(bundle, sums.as_bytes(), signer).map_err(|e| format!("SHA256SUMS: {e}"))?;
    parse_sums(sums).into_iter().find(|(_, n)| n == name).map(|(h, _)| h).ok_or_else(|| format!("SHA256SUMS has no {name}"))
}

fn get_text(url: &str) -> Result<String, String> {
    let mut resp = agent(Duration::from_secs(60)).get(url).call().map_err(|e| format!("{url}: {e}"))?;
    if resp.status().as_u16() != 200 {
        return Err(format!("{url}: HTTP {}", resp.status().as_u16()));
    }
    resp.body_mut().read_to_string().map_err(|e| format!("{url}: {e}"))
}

/// Download `asset` into `dest`, calling `progress(done, total)` as it goes.
pub fn download(asset: &Asset, dest: &Path, progress: &dyn Fn(u64, u64)) -> Result<(), String> {
    let mut resp = agent(Duration::from_secs(60)).get(&asset.url).call().map_err(|e| format!("{}: {e}", asset.name))?;
    if resp.status().as_u16() != 200 {
        return Err(format!("{}: HTTP {}", asset.name, resp.status().as_u16()));
    }
    let total = resp.headers().get("content-length").and_then(|v| v.to_str().ok()).and_then(|s| s.parse().ok()).unwrap_or(asset.size);
    let mut reader = resp.body_mut().with_config().limit(u64::MAX).reader();
    let tmp = leftovers::unfinished(dest);
    let mut out = std::fs::File::create(&tmp).map_err(|e| format!("{}: {e}", tmp.display()))?;
    let (mut buf, mut done) = (vec![0u8; 1 << 16], 0u64);
    loop {
        let n = reader.read(&mut buf).map_err(|e| format!("{}: {e}", asset.name))?;
        if n == 0 {
            break;
        }
        out.write_all(&buf[..n]).map_err(|e| format!("{}: {e}", tmp.display()))?;
        done += n as u64;
        progress(done, total);
    }
    drop(out);
    std::fs::rename(&tmp, dest).map_err(|e| format!("{}: {e}", dest.display()))
}

/// An update downloaded, verified and unpacked, ready to apply.
#[derive(Clone, Debug)]
pub struct Staged {
    pub version: String,
    pub kind: Kind,
    /// The new app (macOS: noshape.app; Windows portable / Linux: the folder with the executable) or installer.
    pub payload: PathBuf,
    /// Keeps other copies of the app from removing it while it waits.
    _in_use: Option<Arc<File>>,
}

/// Download this install's asset of `release` into `dir`, check it against SHA256SUMS signed by `signer` (see
/// [`signer`]), and unpack it (a macOS app must carry noshape's Developer ID signature). Nothing is
/// applied. Older updates in `dir` are removed then. What an earlier start or another copy of the app downloaded is
/// used as it is.
pub fn prepare(release: &Release, kind: &Kind, dir: &Path, signer: &str, progress: &dyn Fn(u64, u64)) -> Result<Staged, String> {
    let v = release.version().to_string();
    let name = kind.asset_name(&v).ok_or_else(|| match kind {
        Kind::Unsupported(why) => why.clone(),
        _ => "no update for this install".into(),
    })?;
    let need = |n: &str| release.asset(n).ok_or_else(|| format!("the release has no {n}"));
    let (asset, sums, bundle) = (need(&name)?, need("SHA256SUMS")?, need(SUMS_BUNDLE)?);
    // SHA256SUMS first: signed for this release, it names the file's checksum.
    let sha = signed_checksum(&get_text(&sums.url)?, get_text(&bundle.url)?.as_bytes(), signer, &name)?;
    std::fs::create_dir_all(dir).map_err(|e| format!("{}: {e}", dir.display()))?;
    let _one_at_a_time = leftovers::preparing(dir);
    let another_waits = leftovers::is_in_use(dir);
    let in_use = leftovers::in_use(dir);
    let file = dir.join(&name);
    if sha256_file(&file).is_ok_and(|there| there == sha) {
        let size = std::fs::metadata(&file).map_or(asset.size, |m| m.len());
        progress(size, size);
    } else {
        download(asset, &file, progress)?;
        let got = sha256_file(&file)?;
        if got != sha {
            let _ = std::fs::remove_file(&file);
            return Err(format!("{name}: checksum {got}, SHA256SUMS says {sha}"));
        }
    }
    let staged = dir.join(format!("staged-{v}"));
    let waiting = if another_waits && leftovers::unpacked(&staged).is_file() { payload_in(&staged, kind).ok() } else { None };
    let payload = match waiting {
        Some(payload) => payload,
        None => unpack(&file, kind, &staged)?,
    };
    if matches!(kind, Kind::MacBundle { .. }) {
        developer_id(&payload)?;
    }
    drop(in_use);
    if let Ok(new) = semver::Version::parse(&v) {
        leftovers::remove(dir, &|old| *old < new);
    }
    Ok(Staged { version: v, kind: kind.clone(), payload, _in_use: leftovers::in_use(dir) })
}

/// The app at `app` is sealed by a Developer ID Application certificate of [`APPLE_TEAM`] (Apple's designated
/// requirement for Developer ID, the team pinned).
fn developer_id(app: &Path) -> Result<(), String> {
    let req = format!("=anchor apple generic and certificate 1[field.1.2.840.113635.100.6.2.6] exists and certificate leaf[field.1.2.840.113635.100.6.1.13] exists and certificate leaf[subject.OU] = \"{APPLE_TEAM}\"");
    let mut c = quiet("/usr/bin/codesign");
    c.args(["--verify", "--deep", "--strict", "-R"]).arg(req).arg(app);
    run(c, "the new app's signature isn't noshape's Developer ID")
}

/// A system program by its full path (never one found first on PATH), with no console window on Windows.
fn quiet(program: &str) -> Command {
    #[cfg(windows)]
    let program = format!(r"{}\System32\{program}", std::env::var("SystemRoot").unwrap_or_else(|_| r"C:\Windows".into()));
    let mut c = Command::new(program);
    c.stdin(Stdio::null());
    #[cfg(windows)]
    std::os::windows::process::CommandExt::creation_flags(&mut c, 0x0800_0000);
    c
}

fn run(mut c: Command, what: &str) -> Result<(), String> {
    let out = c.output().map_err(|e| format!("{what}: {e}"))?;
    if out.status.success() { Ok(()) } else { Err(format!("{what}: {}", String::from_utf8_lossy(&out.stderr).trim())) }
}

/// The verified download unpacked (installers and .debs are used as they are).
fn unpack(file: &Path, kind: &Kind, to: &Path) -> Result<PathBuf, String> {
    if matches!(kind, Kind::WindowsInstalled { .. } | Kind::LinuxDeb { .. }) {
        return Ok(file.into());
    }
    let _ = std::fs::remove_file(leftovers::unpacked(to));
    let _ = std::fs::remove_dir_all(to);
    std::fs::create_dir_all(to).map_err(|e| format!("{}: {e}", to.display()))?;
    // ditto keeps a macOS app's signature; elsewhere the system's tar (Windows' bsdtar reads zips too).
    let mut c = if matches!(kind, Kind::MacBundle { .. }) {
        let mut c = quiet("/usr/bin/ditto");
        c.arg("-x").arg("-k");
        c
    } else {
        let mut c = quiet(if cfg!(windows) { "tar.exe" } else if Path::new("/usr/bin/tar").is_file() { "/usr/bin/tar" } else { "/bin/tar" });
        c.arg("-xf");
        c
    };
    c.arg(file);
    if !matches!(kind, Kind::MacBundle { .. }) {
        c.arg("-C");
    }
    c.arg(to);
    run(c, "unpacking the update")?;
    let payload = payload_in(to, kind)?;
    let _ = std::fs::write(leftovers::unpacked(to), "");
    Ok(payload)
}

/// The new app in the folder its archive was unpacked into.
fn payload_in(to: &Path, kind: &Kind) -> Result<PathBuf, String> {
    let want = match kind {
        Kind::MacBundle { .. } => "noshape.app",
        Kind::WindowsPortable { .. } => "noshape.exe",
        _ => "noshape",
    };
    find(to, want, 2).ok_or_else(|| format!("the update has no {want}"))
}

/// `name` in `dir` or its subfolders, `depth` levels down: the folder holding it (the bundle itself for an .app).
fn find(dir: &Path, name: &str, depth: usize) -> Option<PathBuf> {
    let direct = dir.join(name);
    if name.ends_with(".app") && direct.is_dir() {
        return Some(direct);
    }
    if !name.ends_with(".app") && direct.is_file() {
        return Some(dir.into());
    }
    if depth == 0 {
        return None;
    }
    std::fs::read_dir(dir).ok()?.flatten().filter(|e| e.path().is_dir()).find_map(|e| find(&e.path(), name, depth - 1))
}

// ------------------------------------------------------------------ apply

const MAC_HELPER: &str = r#"#!/bin/sh
# noshape's update helper (crates/update): once the app has quit, swap the bundle for the new one, then open it with
# the documents that were open.
pid="$1" bundle="$2" new="$3" list="$4"
dir="$(dirname "$0")"
log() {
  echo "$(date +%Y-%m-%dT%H:%M:%S%z) helper: $*" >> "$dir/update-helper.log"
  [ -z "$NOSHAPE_UPDATE_LOG" ] || echo "helper: $*" >> "$NOSHAPE_UPDATE_LOG"
}
# Until it has ended (a zombie its parent hasn't reaped yet counts as ended).
while kill -0 "$pid" 2>/dev/null && ! ps -o stat= -p "$pid" | grep -q Z; do sleep 0.2; done
old="$bundle.old.$$"
exe="$old/Contents/MacOS/noshape"
file="$(stat -f %i "$bundle/Contents/MacOS/noshape")"
if mv "$bundle" "$old" 2>/dev/null && mv "$new" "$bundle" 2>/dev/null; then
  others="$(/usr/sbin/lsof -a -d txt -t "$exe" 2>/dev/null)"
  rm -rf "$old"
else
  [ -d "$bundle" ] || mv "$old" "$bundle"
  # Applications not writable by this user: the system's password prompt.
  others=$(/usr/bin/osascript -e "do shell script \"rm -rf '$old' && mv '$bundle' '$old' && mv '$new' '$bundle' && { /usr/sbin/lsof -a -d txt -t '$exe' 2>/dev/null | /usr/bin/xargs; rm -rf '$old'; }\" with administrator privileges") || { log "swap failed"; open -n "$bundle" --args --update-failed "The update was not installed: noshape could not be replaced in its folder (the password prompt was declined or failed). Restart from the update card to try again." --reopen "$list"; exit 1; }
fi
log "swapped $bundle"
# Other copies still running the replaced file (a coding agent's `noshape mcp`, a terminal's `noshape`) are closed; the
# agents start the new one when they need it. A process's first `txt` file is its program: a debugger that only maps
# noshape's stays.
for p in $others; do
  [ "$(/usr/sbin/lsof -a -p "$p" -d txt -F i 2>/dev/null | sed -n 's/^i//p' | head -n 1)" = "$file" ] || continue
  kill "$p" 2>/dev/null && log "closing $bundle ($p)"
done
if [ -n "$NOSHAPE_UPDATE_LOG" ]; then
  open -n "$bundle" --env "NOSHAPE_UPDATE_LOG=$NOSHAPE_UPDATE_LOG" --args --reopen "$list"
else
  open -n "$bundle" --args --reopen "$list"
fi
"#;

const LINUX_HELPER: &str = r#"#!/bin/sh
# noshape's update helper (crates/update): once the app has quit, put the new binary in place (or install the new
# .deb), then start it with the documents that were open.
pid="$1" mode="$2" bin="$3" new="$4" list="$5"
dir="$(dirname "$0")"
log() {
  echo "$(date +%Y-%m-%dT%H:%M:%S%z) helper: $*" >> "$dir/update-helper.log"
  [ -z "$NOSHAPE_UPDATE_LOG" ] || echo "helper: $*" >> "$NOSHAPE_UPDATE_LOG"
}
# Until it has ended (a zombie its parent hasn't reaped yet counts as ended).
while kill -0 "$pid" 2>/dev/null && ! ps -o stat= -p "$pid" | grep -q Z; do sleep 0.2; done
if [ "$mode" = deb ]; then
  pkexec apt-get install -y "$new" > "$dir/update-install.log" 2>&1 || { log "pkexec apt-get failed"; env -u NOSHAPE_UPDATE_AUTORESTART setsid "$bin" --update-failed "The update was not installed: the package install was declined or failed. Restart from the update card to try again." --reopen "$list" > /dev/null 2>&1 < /dev/null & exit 1; }
elif ! { cp "$new/noshape" "$bin.new" 2>/dev/null && chmod 755 "$bin.new" && mv -f "$bin.new" "$bin"; }; then
  rm -f "$bin.new"
  pkexec install -m 755 "$new/noshape" "$bin" || { log "install failed"; env -u NOSHAPE_UPDATE_AUTORESTART setsid "$bin" --update-failed "The update was not installed: noshape could not be replaced (the password prompt was declined or failed). Restart from the update card to try again." --reopen "$list" > /dev/null 2>&1 < /dev/null & exit 1; }
fi
log "swapped $bin"
# Other copies still running the replaced file (a coding agent's `noshape mcp`, a terminal's `noshape`) are closed; the
# agents start the new one when they need it.
for p in $(ls -l /proc/[0-9]*/exe 2>/dev/null | grep -F -- " -> $bin (deleted)" | sed 's|^.* /proc/\([0-9]*\)/exe .*$|\1|'); do
  kill "$p" 2>/dev/null && log "closing $bin ($p)"
done
env -u NOSHAPE_UPDATE_AUTORESTART setsid "$bin" --reopen "$list" > /dev/null 2>&1 < /dev/null &
"#;

const WINDOWS_HELPER: &str = r#"# noshape's update helper (crates/update): once the app has quit, run the new installer silently (the install
# folder, its PATH entry and the agents' connections stay) or swap the portable exe, then start noshape with the
# documents that were open. If the update can't be installed, the old noshape starts again and says why.
param([int]$AppPid, [string]$Mode, [string]$Exe, [string]$Payload, [string]$List, [string]$Version)
$HelperLog = Join-Path (Split-Path $Payload) 'update-helper.log'
$InstallLog = Join-Path (Split-Path $Payload) 'update-install.log'
function Log($m) {
  Add-Content -Path $HelperLog -Value "$(Get-Date -Format o) helper: $m" -ErrorAction SilentlyContinue
  if ($env:NOSHAPE_UPDATE_LOG) { Add-Content -Path $env:NOSHAPE_UPDATE_LOG -Value "helper: $m" }
}
function Start-Noshape($a) {
  Remove-Item Env:NOSHAPE_UPDATE_AUTORESTART -ErrorAction SilentlyContinue
  Start-Process -FilePath $Exe -ArgumentList ($a + @('--reopen', ('"' + $List + '"')))
}
function Failed($why) {
  if ($script:failing) { exit 1 }
  $script:failing = $true
  Log "failed: $why"
  Start-Noshape @('--update-failed', ('"' + $why + '"'))
  exit 1
}
# Whatever goes wrong, the old noshape starts again and says so.
trap { Failed "The update was not installed: $_. Details: $HelperLog" }
while (Get-Process -Id $AppPid -ErrorAction SilentlyContinue) { Start-Sleep -Milliseconds 200 }
# Other copies from the install folder (a coding agent's `noshape mcp`, a terminal's `noshape`) hold the files Windows
# won't replace; the agents start them again when they need them. The installer closes the elevated ones and waits
# for the files to be free.
$dir = Split-Path $Exe
function Close-Copies {
  Get-Process -ErrorAction SilentlyContinue | Where-Object { $_.Path -and (Split-Path $_.Path) -eq $dir } | ForEach-Object { Log "closing $($_.Path) ($($_.Id))"; Stop-Process -Id $_.Id -Force -ErrorAction SilentlyContinue }
}
# A closed copy holds its file until it has ended, and another may start meanwhile: tried again for 10 seconds.
function Replace-File($from, $to) {
  $until = (Get-Date).AddSeconds(10)
  while ($true) {
    try { Copy-Item $from $to -Force -ErrorAction Stop; return } catch { if ((Get-Date) -gt $until) { throw } }
    Start-Sleep -Milliseconds 100
    Close-Copies
  }
}
Close-Copies
if ($Mode -eq 'installer') {
  # Elevated through Windows' permission prompt; waited on by its handle (not Start-Process -Wait, which waits for
  # everything the installer starts), then judged by the version it installed.
  $si = New-Object System.Diagnostics.ProcessStartInfo $Payload
  $si.Arguments = "/VERYSILENT /SUPPRESSMSGBOXES /NORESTART /NOCANCEL `"/LOG=$InstallLog`""
  $si.Verb = 'runas'
  $si.UseShellExecute = $true
  try { $p = [System.Diagnostics.Process]::Start($si) } catch { Failed "The update was not installed: Windows' permission prompt was declined or failed. Restart from the update card to try again." }
  # Its handle kept: ExitCode reads through it.
  $null = $p.Handle
  if (-not $p.WaitForExit(15 * 60 * 1000)) { Failed "The update was not installed: its installer hasn't finished after 15 minutes. Details: $InstallLog" }
  $code = try { $p.ExitCode } catch { '?' }
  $key = 'HKLM:\SOFTWARE\Microsoft\Windows\CurrentVersion\Uninstall\{6E0B3C55-2D7A-4C4B-9C8E-5F1A4E2B7D10}_is1'
  $got = (Get-ItemProperty $key -ErrorAction SilentlyContinue).DisplayVersion
  Log "installer exit $code, installed $got"
  if ($got -ne $Version) {
    # The installer's own reason when it gave one (another program holding noshape's files, say).
    $said = Select-String -Path $InstallLog -Pattern 'PrepareToInstall failed: (.+)' -ErrorAction SilentlyContinue | Select-Object -Last 1
    $why = if ($said) { $said.Matches[0].Groups[1].Value.Trim() } else { 'Close noshape everywhere it runs, then restart from the update card.' }
    Failed "The update was not installed: its installer stopped (code $code). $why Details: $InstallLog"
  }
} else {
  # The launcher first: it starts any version, so the old noshape is whole when the exe can't be replaced.
  if (Test-Path (Join-Path $Payload 'noshape.com')) { Replace-File (Join-Path $Payload 'noshape.com') (Join-Path $dir 'noshape.com') }
  Replace-File (Join-Path $Payload 'noshape.exe') $Exe
}
Log "swapped $Exe"
Start-Noshape @()
"#;

/// Start the helper that applies `staged` once process `pid` (the app) has quit, then starts the new version with
/// `--reopen <list>` (a JSON list of the documents that were open). The helper runs on its own: quit the app next.
pub fn apply(staged: &Staged, list: &Path, pid: u32) -> Result<(), String> {
    if !staged.payload.exists() {
        return Err("the downloaded update is gone; Noshape downloads it again in a few minutes".into());
    }
    let dir = staged.payload.parent().unwrap_or(Path::new(".")).to_path_buf();
    let write = |name: &str, text: &str| -> Result<PathBuf, String> {
        let p = dir.join(name);
        std::fs::write(&p, text).map_err(|e| format!("{}: {e}", p.display()))?;
        Ok(p)
    };
    let pid = pid.to_string();
    let mut c = match &staged.kind {
        Kind::MacBundle { bundle } => {
            let mut c = quiet("/bin/sh");
            c.arg(write("update-helper.sh", MAC_HELPER)?).arg(&pid).arg(bundle).arg(&staged.payload).arg(list);
            c
        }
        Kind::LinuxTar { bin } | Kind::LinuxDeb { bin } => {
            let mut c = quiet("/bin/sh");
            let mode = if matches!(staged.kind, Kind::LinuxDeb { .. }) { "deb" } else { "tar" };
            c.arg(write("update-helper.sh", LINUX_HELPER)?).arg(&pid).arg(mode).arg(bin).arg(&staged.payload).arg(list);
            c
        }
        Kind::WindowsInstalled { exe } | Kind::WindowsPortable { exe } => {
            let mut c = quiet(r"WindowsPowerShell\v1.0\powershell.exe");
            let mode = if matches!(staged.kind, Kind::WindowsInstalled { .. }) { "installer" } else { "portable" };
            c.args(["-NoProfile", "-NonInteractive", "-ExecutionPolicy", "Bypass", "-WindowStyle", "Hidden", "-File"]).arg(write("update-helper.ps1", WINDOWS_HELPER)?).arg(&pid).arg(mode).arg(exe).arg(&staged.payload).arg(list).arg(&staged.version);
            c
        }
        Kind::Unsupported(why) => return Err(why.clone()),
    };
    c.stdout(Stdio::null()).stderr(Stdio::null());
    // Its own process group: the helper outlives the app.
    #[cfg(unix)]
    std::os::unix::process::CommandExt::process_group(&mut c, 0);
    c.spawn().map(|_| ()).map_err(|e| format!("starting the update helper: {e}"))
}

#[cfg(all(test, windows))]
mod windows_tests;

#[cfg(all(test, target_os = "macos"))]
mod tests {
    use super::*;
    use std::io::{BufRead, BufReader};
    use std::os::unix::{fs::PermissionsExt, process::CommandExt};
    use std::process::Child;

    const EXE: &str = "Contents/MacOS/noshape";

    /// Not a check: the program the tests below run as noshape. It says that it runs, then waits for its input to end.
    #[test]
    fn stand_in() {
        if std::env::var_os("NOSHAPE_STAND_IN").is_none() {
            return;
        }
        println!("\nrunning");
        std::io::stdin().read_line(&mut String::new()).unwrap();
    }

    /// `program` (a copy of this test's own binary) under the name `name`, once it runs: before that, macOS still
    /// checks the new file, and ends it by itself when the file moves.
    fn started(program: &Path, name: &str) -> Child {
        let mut c = Command::new(program).arg0(name).args(["--exact", "tests::stand_in", "--nocapture"]).env("NOSHAPE_STAND_IN", "1").stdin(Stdio::piped()).stdout(Stdio::piped()).spawn().unwrap();
        let mut lines = BufReader::new(c.stdout.take().unwrap()).lines();
        assert!(lines.any(|l| l.unwrap() == "running"), "{name} didn't start");
        c
    }

    fn script(path: &Path, text: &str) {
        std::fs::write(path, format!("#!/bin/sh\n{text}\n")).unwrap();
        std::fs::set_permissions(path, PermissionsExt::from_mode(0o755)).unwrap();
    }

    /// The macOS helper with stand-ins for `open` and, when `locked` (a folder this user can't write to), for the
    /// password prompt: the bundle is swapped and the log lies beside the download. Every copy running the replaced
    /// file is closed, whatever name it was started under and also when it started during the swap; a noshape
    /// installed elsewhere and a program that only has the file open stay.
    fn swaps_and_closes(name: &str, locked: bool) {
        let home = std::env::temp_dir().canonicalize().unwrap().join(format!("noshape-mac-helper-{name}-{}", std::process::id()));
        let (apps, new, stub, cache) = (home.join("apps"), home.join("cache/noshape.app"), home.join("stub"), home.join("cache"));
        let (bundle, elsewhere, at_swap, go) = (apps.join("noshape.app"), home.join("other/noshape.app"), home.join("at-swap"), home.join("go"));
        for dir in [bundle.join("Contents/MacOS"), new.join("Contents/MacOS"), elsewhere.join("Contents/MacOS"), stub.clone()] {
            std::fs::create_dir_all(dir).unwrap();
        }
        let program = bundle.join(EXE);
        for copy in [&program, &elsewhere.join(EXE)] {
            std::fs::copy(std::env::current_exe().unwrap(), copy).unwrap();
        }
        std::fs::write(new.join(EXE), "new").unwrap();
        script(&stub.join("open"), &format!("echo \"$*\" > '{}'", home.join("opened").display()));
        let wait = format!("touch '{}'; while [ ! -e '{}' ]; do sleep 0.05; done", at_swap.display(), go.display());
        let helper = if locked {
            let prompt = stub.join("osascript");
            let script_only = r#"s="${2#do shell script \"}"; s="${s%\" with administrator privileges}""#;
            script(&prompt, &format!("{wait}\n{script_only}\nchmod 755 '{0}'; /bin/sh -c \"$s\"; r=$?; chmod 555 '{0}'; exit $r", apps.display()));
            MAC_HELPER.replace("/usr/bin/osascript", prompt.to_str().unwrap())
        } else {
            script(&stub.join("mv"), &format!("{wait}\nexec /bin/mv \"$@\""));
            MAC_HELPER.to_string()
        };
        std::fs::write(cache.join("update-helper.sh"), helper).unwrap();

        let mut old = vec![started(&program, program.to_str().unwrap()), started(&program, "my-agent")];
        let mut others = [started(&elsewhere.join(EXE), "noshape"), Command::new("/usr/bin/tail").arg("-f").arg(&program).stdout(Stdio::null()).spawn().unwrap()];
        if locked {
            std::fs::set_permissions(&apps, PermissionsExt::from_mode(0o555)).unwrap();
        }
        let mut app = Command::new("/usr/bin/true").spawn().unwrap();
        let path = format!("{}:/usr/bin:/bin:/usr/sbin", stub.display());
        let mut helper = Command::new("/bin/sh").arg(cache.join("update-helper.sh")).arg(app.id().to_string()).arg(&bundle).arg(&new).arg(home.join("reopen.json")).env("PATH", path).spawn().unwrap();
        while !at_swap.exists() {
            assert!(helper.try_wait().unwrap().is_none(), "the helper ended before the swap");
            std::thread::sleep(std::time::Duration::from_millis(20));
        }
        old.push(started(&program, "noshape"));
        std::fs::write(&go, "").unwrap();
        let done = helper.wait().unwrap();
        app.wait().unwrap();
        std::fs::set_permissions(&apps, PermissionsExt::from_mode(0o755)).unwrap();

        let log = std::fs::read_to_string(cache.join("update-helper.log")).unwrap();
        let closed = old.iter().map(|c| log.contains(&format!("({})", c.id()))).collect::<Vec<_>>();
        let stayed = others.iter_mut().map(|c| c.try_wait().unwrap().is_none()).collect::<Vec<_>>();
        for c in old.iter_mut().chain(&mut others) {
            // Those still running, so that a failed test leaves none behind.
            let _ = c.kill();
            c.wait().unwrap();
        }
        assert!(done.success() && log.contains("helper: swapped"), "{log}");
        assert_eq!(std::fs::read_to_string(bundle.join(EXE)).unwrap(), "new");
        assert_eq!(closed, [true; 3], "closed: started plainly, under another name, during the swap\n{log}");
        assert_eq!(stayed, [true; 2], "stayed: a noshape elsewhere, a program with the file open\n{log}");
        assert_eq!(std::fs::read_dir(&apps).unwrap().count(), 1);
        assert!(std::fs::read_to_string(home.join("opened")).unwrap().contains("--reopen"));
        std::fs::remove_dir_all(home).unwrap();
    }

    #[test]
    fn the_mac_helper_swaps_the_bundle_and_closes_the_other_copies() {
        swaps_and_closes("own", false);
    }

    #[test]
    fn the_mac_helper_closes_the_other_copies_after_the_password_prompt() {
        swaps_and_closes("locked", true);
    }
}
