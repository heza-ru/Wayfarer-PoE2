//! Serves the app to a normal browser, for testing the interface. Only reachable from this computer.
//!
//! cargo run --release -p companion-core --example dev_server -- <pob> <art> <builds> <data> <web> <game>

use std::path::{Path, PathBuf};
use std::sync::Arc;

use companion_core::{Core, Folders};
use serde_json::{json, Value};
use tiny_http::{Header, Response, Server};

fn main() -> anyhow::Result<()> {
    env_logger::init();
    let args: Vec<PathBuf> = std::env::args_os().skip(1).map(PathBuf::from).collect();
    let [pob, art, builds, data, web, game] = args.as_slice() else { anyhow::bail!("give the six folders") };
    let core = Arc::new(Core::new(Folders { pob: pob.clone(), art: art.clone(), builds: builds.clone(), data: data.clone(), game: game.clone() })?);
    let server = Arc::new(Server::http("127.0.0.1:4317").map_err(|e| anyhow::anyhow!("{e}"))?);
    println!("http://127.0.0.1:4317");
    let threads: Vec<_> = (0..6)
        .map(|_| {
            let (server, core, web) = (server.clone(), core.clone(), web.clone());
            std::thread::spawn(move || {
                while let Ok(request) = server.recv() {
                    serve(&core, &web, request);
                }
            })
        })
        .collect();
    for thread in threads {
        let _ = thread.join();
    }
    Ok(())
}

fn serve(core: &Core, web: &Path, mut request: tiny_http::Request) {
    let path = request.url().split('?').next().unwrap_or_default().trim_start_matches('/').to_string();
    let (body, kind) = if let Some(command) = path.strip_prefix("api/") {
        let mut body = String::new();
        let _ = request.as_reader().read_to_string(&mut body);
        let reply = match core.call(command, serde_json::from_str(&body).unwrap_or(Value::Null)) {
            Ok(value) => json!({ "ok": value }),
            Err(e) => json!({ "error": format!("{e:#}") }),
        };
        (reply.to_string().into_bytes(), "application/json")
    } else if let Some(asset) = path.strip_prefix("asset/") {
        match core.asset(asset) {
            Some(found) => found,
            None => {
                let _ = request.respond(Response::empty(404));
                return;
            }
        }
    } else {
        let file = if path.is_empty() { "index.html" } else { &path };
        let kind = match file.rsplit('.').next() {
            Some("html") => "text/html",
            Some("js") => "text/javascript",
            Some("css") => "text/css",
            Some("ttf") => "font/ttf",
            _ => "application/octet-stream",
        };
        (std::fs::read(web.join(file)).unwrap_or_default(), kind)
    };
    let header = Header::from_bytes("Content-Type", kind).expect("valid header");
    let _ = request.respond(Response::from_data(body).with_header(header));
}
