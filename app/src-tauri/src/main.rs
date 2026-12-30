//! The desktop window. Everything it can do is in `companion-core`.
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use std::path::PathBuf;
use std::sync::Arc;

use anyhow::Result;
use companion_core::{Core, Folders};
use percent_encoding::percent_decode_str;
use serde_json::Value;
use tauri::http::Response;
use tauri::{App, Manager, State};

#[global_allocator]
static ALLOCATOR: mimalloc::MiMalloc = mimalloc::MiMalloc;

/// Calculations and downloads take time, so they run away from the window's thread.
#[tauri::command]
async fn call(core: State<'_, Arc<Core>>, command: String, args: Value) -> Result<Value, String> {
    let core = core.inner().clone();
    tauri::async_runtime::spawn_blocking(move || core.call(&command, args).map_err(|e| format!("{e:#}"))).await.map_err(|e| e.to_string())?
}

fn setup(app: &App) -> Result<()> {
    // Development builds have no installed folders next to them
    let folder = |variable: &str, name: &str| -> Result<PathBuf> {
        match std::env::var_os(variable) {
            Some(path) => Ok(path.into()),
            None => {
                let path = app.path().resource_dir()?.join(name);
                // Windows' long form of a path confuses the AI apps it is handed to
                Ok(path.to_str().and_then(|p| p.strip_prefix(r"\\?\")).map(PathBuf::from).unwrap_or(path))
            }
        }
    };
    let builds = match std::env::var_os("POE2_BUILDS") {
        Some(path) => path.into(),
        None => app.path().document_dir()?.join("Path of Building (PoE2)").join("Builds"),
    };
    let game = match std::env::var_os("POE2_GAME_DOCUMENTS") {
        Some(path) => path.into(),
        None => app.path().document_dir()?.join("My Games").join("Path of Exile 2"),
    };
    // The AI connector has its own engine folder beside this one, because both can run at once
    let data = app.path().local_data_dir()?.join("poe2-companion").join("app");
    let core = Core::new(Folders { pob: folder("POE2_POB_ROOT", "pob")?, art: folder("POE2_ART", "art")?, builds, data, game })?;
    app.manage(Arc::new(core));
    Ok(())
}

fn main() {
    env_logger::init();
    tauri::Builder::default()
        .setup(|app| Ok(setup(app)?))
        .register_asynchronous_uri_scheme_protocol("poe", |context, request, responder| {
            let core = context.app_handle().state::<Arc<Core>>().inner().clone();
            let path = percent_decode_str(request.uri().path().trim_start_matches('/')).decode_utf8_lossy().into_owned();
            tauri::async_runtime::spawn_blocking(move || {
                // The window's own address differs from this one, and the tree reads the pictures' pixels
                let reply = Response::builder().header("Access-Control-Allow-Origin", "*");
                let reply = match core.asset(&path) {
                    Some((body, kind)) => reply.header("Content-Type", kind).header("Cache-Control", "max-age=86400").body(body),
                    None => reply.status(404).body(Vec::new()),
                };
                responder.respond(reply.expect("valid reply"));
            });
        })
        .invoke_handler(tauri::generate_handler![call])
        .run(tauri::generate_context!())
        .expect("the window could not be opened");
}
