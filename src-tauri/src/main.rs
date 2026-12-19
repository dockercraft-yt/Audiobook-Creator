#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use audiobook_server::Api;
use serde_json::Value;
use std::path::PathBuf;
use tauri::Manager;

/// FFmpeg/FFprobe liegen im installierten Paket neben der Programmdatei (Tauri-Sidecar).
/// Fehlen sie (z. B. im Entwicklungsmodus oder bei deb-Paketen), gelten die System-Programme.
fn use_bundled_ffmpeg() {
    let Some(dir) = std::env::current_exe().ok().and_then(|e| e.parent().map(PathBuf::from)) else { return };
    for (var, name) in [("ABC_FFMPEG", "ffmpeg"), ("ABC_FFPROBE", "ffprobe")] {
        let p = dir.join(format!("{name}{}", std::env::consts::EXE_SUFFIX));
        if std::env::var_os(var).is_none() && p.is_file() {
            std::env::set_var(var, p);
        }
    }
}

/// Einziger Einstiegspunkt der Oberfläche: derselbe Verteiler wie im Docker-Server, aber ohne Netzwerk.
#[tauri::command]
async fn api(state: tauri::State<'_, Api>, cmd: String, args: Value) -> Result<Value, String> {
    state.call(&cmd, args).await.map_err(|e| format!("{e:#}"))
}

fn main() {
    use_bundled_ffmpeg();
    tauri::Builder::default()
        .plugin(tauri_plugin_dialog::init())
        .invoke_handler(tauri::generate_handler![api])
        .setup(|app| {
            // Logdatei im Log-Ordner der App (Linux: ~/.local/share/<id>/logs, Windows: %LOCALAPPDATA%, macOS: ~/Library/Logs).
            let log = app.path().app_log_dir().ok().map(|d| d.join("audiobook-creator.log"));
            audiobook_server::init_logging(log.as_deref());
            if let Some(l) = &log {
                tracing::info!("Logdatei: {}", l.display());
            }
            app.manage(Api::new(None)?);
            Ok(())
        })
        .run(tauri::generate_context!())
        .expect("Fehler beim Start der Anwendung");
}
