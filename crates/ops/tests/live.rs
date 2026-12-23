//! Live mode: with a document served (as the app serves its open
//! documents), calls for it run in the server's context, on its session.

use noshape_ops::{Ctx, registry};
use serde_json::{Value, json};

fn call(ctx: &mut Ctx, tool: &str, args: Value) -> Result<Value, noshape_ops::OpError> {
    registry::run(ctx, registry::by_tool_name(tool).expect("tool"), &args).map(|o| o.value)
}

#[test]
fn calls_for_a_served_document_run_in_the_server() {
    let dir = std::env::temp_dir().join(format!("noshape-live-test-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let path = dir.join("live.noshape");
    let _ = std::fs::remove_file(&path);
    // The "app": its own context, serving the document from a thread.
    let mut app = Ctx::new();
    app.serving = true;
    call(&mut app, "document_create", json!({ "path": path.to_str().unwrap() })).unwrap();
    let (tx, rx) = std::sync::mpsc::channel::<noshape_ops::live::Request>();
    let tx = std::sync::Mutex::new(tx);
    let server = noshape_ops::live::serve(&path, move |r| {
        let _ = tx.lock().unwrap().send(r);
    })
    .unwrap();
    let app_thread = std::thread::spawn(move || {
        let mut n = 0;
        while let Ok(req) = rx.recv() {
            let tool = if req.tool == "document_open" { "document_info".to_string() } else { req.tool.clone() };
            let args = if req.tool == "document_open" { json!({}) } else { req.args.clone() };
            let r = registry::run(&mut app, registry::by_tool_name(&tool).unwrap(), &args);
            req.answer(r);
            n += 1;
            if n == 4 {
                break;
            }
        }
        app
    });
    // The "CLI": opens the path; everything runs in the app.
    let mut cli = Ctx::new();
    let info = call(&mut cli, "document_open", json!({ "path": path.to_str().unwrap() })).unwrap();
    assert_eq!(info["name"], "live", "{info}");
    assert!(cli.open_paths().is_empty(), "the CLI didn't open the file itself");
    let sk = call(&mut cli, "sketch_create", json!({ "plane": "plane:top" })).unwrap();
    assert!(sk["sketch"].is_string(), "{sk}");
    // Errors come back with their parameter.
    let e = call(&mut cli, "sketch_draw", json!({ "sketch": sk["sketch"], "tool": "nope", "points": [[0, 0]] })).unwrap_err();
    assert_eq!(e.param.as_deref(), Some("tool"), "{e:?}");
    let h = call(&mut cli, "history_list", json!({ "limit": 1 })).unwrap();
    assert!(h["history"][0]["description"].as_str().unwrap().contains("Sketch 1"), "{h}");
    let mut app = app_thread.join().unwrap();
    // The edit is in the app's session (its undo stack).
    let undo = call(&mut app, "document_info", json!({})).unwrap();
    assert_eq!(undo["can_undo"], true, "{undo}");
    // Closing the server removes the discovery file: calls go to the file again.
    drop(server);
    assert!(noshape_ops::live::server_for(&path).is_none());
    let _ = std::fs::remove_dir_all(&dir);
}

/// Navigation items (Switch to reference…) in live mode: the call runs in
/// the app, which then shows the target tab (the app takes the context's
/// `ui_requests` after each call, as crates/app's live server does).
#[test]
fn switch_to_reference_switches_the_apps_tab() {
    let dir = std::env::temp_dir().join(format!("noshape-live-nav-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let path = dir.join("nav.noshape");
    let _ = std::fs::remove_file(&path);
    let mut app = Ctx::new();
    app.serving = true;
    call(&mut app, "document_create", json!({ "path": path.to_str().unwrap() })).unwrap();
    let (tx, rx) = std::sync::mpsc::channel::<noshape_ops::live::Request>();
    let tx = std::sync::Mutex::new(tx);
    let server = noshape_ops::live::serve(&path, move |r| {
        let _ = tx.lock().unwrap().send(r);
    })
    .unwrap();
    // The CLI's six calls below.
    let app_thread = std::thread::spawn(move || {
        let mut shown = Vec::new();
        for _ in 0..6 {
            let Ok(req) = rx.recv() else { break };
            let tool = if req.tool == "document_open" { "document_info".to_string() } else { req.tool.clone() };
            let args = if req.tool == "document_open" { json!({}) } else { req.args.clone() };
            let r = registry::run(&mut app, registry::by_tool_name(&tool).unwrap(), &args);
            shown.extend(std::mem::take(&mut app.ui_requests));
            req.answer(r);
        }
        shown
    });
    let mut cli = Ctx::new();
    call(&mut cli, "document_open", json!({ "path": path.to_str().unwrap() })).unwrap();
    call(&mut cli, "sketch_create", json!({ "plane": "plane:top" })).unwrap();
    let s = call(&mut cli, "sketch_draw", json!({ "sketch": "Sketch 1", "tool": "corner_rectangle", "points": [[0, 0], [40, 20]] })).unwrap();
    call(&mut cli, "feature_add", json!({ "type": "extrude", "params": { "entities": [s["regions"][0]["id"]], "depth": "10 mm" } })).unwrap();
    let d = call(&mut cli, "drawing_create", json!({ "source": "Part Studio 1", "template": "ISO A3", "suggested_views": true })).unwrap();
    let r = call(&mut cli, "drawing_switch_to_reference", json!({ "drawing": d["drawing"], "view": d["views"][0]["id"] })).unwrap();
    assert_eq!((r["target"]["name"].clone(), r["shown_in_app"].clone()), (json!("Part Studio 1"), json!(true)), "{r}");
    let shown = app_thread.join().unwrap();
    drop(server);
    assert_eq!(shown.len(), 1, "{shown:?}");
    assert!(matches!(&shown[0], noshape_ops::UiRequest::ActivateTab(t) if t.to_string() == r["target"]["id"].as_str().unwrap()), "{shown:?}");
    let _ = std::fs::remove_dir_all(&dir);
}

/// Servers starting at once (each cleans up stale discovery files first) never
/// hide one another: a file is renamed into place whole, and only an app that
/// is gone makes it stale, never a slow connect on a loaded machine (an ops
/// land run failed with "the CLI didn't open the file itself" when another
/// server's cleanup deleted a live discovery file). A stale file of a finished
/// process is removed.
#[test]
fn servers_starting_together_stay_discoverable_and_stale_files_go() {
    let dir = std::env::temp_dir().join(format!("noshape-live-together-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    // A stale discovery file: a process that has finished, a port nobody listens on.
    let mut child = std::process::Command::new(std::env::current_exe().unwrap()).arg("--list").stdout(std::process::Stdio::null()).stderr(std::process::Stdio::null()).spawn().unwrap();
    let dead_pid = child.id();
    child.wait().unwrap();
    let dead_port = std::net::TcpListener::bind(("127.0.0.1", 0)).unwrap().local_addr().unwrap().port();
    let stale_doc = dir.join("stale.noshape");
    let stale_file = noshape_ops::live::discovery_file(&stale_doc);
    std::fs::create_dir_all(stale_file.parent().unwrap()).unwrap();
    std::fs::write(&stale_file, json!({ "port": dead_port, "token": "x", "pid": dead_pid, "path": stale_doc.to_string_lossy() }).to_string()).unwrap();
    assert!(noshape_ops::live::server_for(&stale_doc).is_none(), "a finished process's file is stale");
    std::thread::scope(|s| {
        for t in 0..6 {
            let dir = &dir;
            s.spawn(move || {
                for k in 0..8 {
                    let path = dir.join(format!("t{t}-{k}.noshape"));
                    let server = noshape_ops::live::serve(&path, |_| {}).unwrap();
                    assert!(noshape_ops::live::server_for(&path).is_some(), "{} isn't discoverable right after serve", path.display());
                    drop(server);
                    assert!(noshape_ops::live::server_for(&path).is_none());
                }
            });
        }
    });
    assert!(!stale_file.exists(), "the stale discovery file was cleaned up");
    let _ = std::fs::remove_dir_all(&dir);
}

/// A second start with a document (a .noshape opened from Explorer or a Linux file manager starts the program again;
/// `noshape <file>` in a terminal) hands the path, made absolute, to the running app and ends; with no app running it
/// opens the document itself.
#[test]
fn a_second_start_hands_its_document_to_the_running_app() {
    let dir = std::env::temp_dir().join(format!("noshape-app-open-test-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let info = dir.join("app.json");
    let doc = dir.join("part.noshape");
    assert!(!noshape_ops::live::open_in_app(&info, &doc), "no app running");
    let (tx, rx) = std::sync::mpsc::channel::<(String, Value)>();
    let tx = std::sync::Mutex::new(tx);
    let server = noshape_ops::live::serve_app(info.clone(), move |r| {
        let _ = tx.lock().unwrap().send((r.tool.clone(), r.args.clone()));
        r.answer(Ok(registry::OpOutput { value: json!({}), images: Vec::new() }));
    })
    .unwrap();
    let cwd = std::env::current_dir().unwrap();
    let relative = std::path::PathBuf::from("some folder").join("part.noshape");
    assert!(noshape_ops::live::open_in_app(&info, &relative));
    let (tool, args) = rx.recv().unwrap();
    assert_eq!(tool, noshape_ops::live::APP_OPEN);
    assert_eq!(args["path"].as_str().map(std::path::PathBuf::from), Some(cwd.join(&relative)));
    drop(server);
    assert!(!noshape_ops::live::open_in_app(&info, &doc), "the app quit");
    let _ = std::fs::remove_dir_all(&dir);
}

/// An app that hangs takes the connection and never answers: the second start opens the document itself.
#[test]
fn a_second_start_does_not_wait_for_an_app_that_hangs() {
    let dir = std::env::temp_dir().join(format!("noshape-app-hangs-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let info = dir.join("app.json");
    let hung = std::net::TcpListener::bind(("127.0.0.1", 0)).unwrap();
    let port = hung.local_addr().unwrap().port();
    std::fs::write(&info, serde_json::json!({ "port": port, "token": "t", "pid": std::process::id(), "path": "" }).to_string()).unwrap();
    let (tx, rx) = std::sync::mpsc::channel();
    let doc = dir.join("a.noshape");
    std::thread::spawn(move || tx.send(noshape_ops::live::open_in_app(&info, &doc)));
    assert_eq!(rx.recv_timeout(std::time::Duration::from_secs(30)), Ok(false));
    std::fs::remove_dir_all(&dir).unwrap();
}
