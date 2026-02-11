use std::{
    process::{Child, Command},
    sync::{Arc, Mutex},
};
use tauri::{path::BaseDirectory, Manager, RunEvent};

/// "geti-inspect-backend.exe" on Windows, "geti-inspect-backend" elsewhere.
fn backend_filename() -> &'static str {
    if cfg!(windows) {
        "geti-inspect-backend.exe"
    } else {
        "geti-inspect-backend"
    }
}

/// Spawns the side-car from Tauri's resource directory.
fn spawn_backend<R: tauri::Runtime>(app: &tauri::App<R>) -> std::io::Result<Child> {
    let backend_path = app
        .path()
        .resolve(backend_filename(), BaseDirectory::Resource)
        .map_err(|error| {
            std::io::Error::other(format!("Failed to resolve backend side-car path: {error}"))
        })?;

    log::info!("Looking for backend side-car at {:?}", backend_path);
    let mut command = Command::new(&backend_path);
    let mut cors_origins = "http://tauri.localhost,tauri://localhost".to_string();

    #[cfg(debug_assertions)]
    {
        cors_origins = format!("{},http://localhost:3000", cors_origins);
    }

    command.env("CORS_ORIGINS", cors_origins);

    #[cfg(all(windows, not(debug_assertions)))]
    {
        use std::os::windows::process::CommandExt;
        command.creation_flags(0x08000000); // CREATE_NO_WINDOW
    }

    let child = command.spawn()?;

    log::info!("Spawned backend: {:?}", backend_path);
    Ok(child)
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    // Shared handle so we can kill it on exit
    let child_handle: Arc<Mutex<Option<Child>>> = Arc::new(Mutex::new(None));

    // Build the app
    let app = tauri::Builder::default()
        .plugin(tauri_plugin_dialog::init())
        .plugin(tauri_plugin_fs::init())
        .setup({
            let child_handle = child_handle.clone();
            move |app| {
                let child = spawn_backend(app).expect("Failed to spawn backend");
                *child_handle.lock().unwrap() = Some(child);

                // Enable WebRTC and media stream on Linux (WebKitGTK)
                #[cfg(target_os = "linux")]
                {
                    let webview = app.get_webview_window("main").unwrap();
                    webview
                        .with_webview(|webview| {
                            use webkit2gtk::{SettingsExt, WebViewExt};
                            if let Some(settings) = webview.inner().settings() {
                                settings.set_enable_webrtc(true);
                                settings.set_enable_media_stream(true);
                                log::info!("WebRTC and MediaStream enabled for WebKitGTK");
                            }
                        })
                        .expect("Failed to configure WebRTC settings");
                }

                #[cfg(debug_assertions)]
                {
                    let window = app.get_webview_window("main").unwrap();
                    window.open_devtools();
                }

                Ok(())
            }
        })
        .invoke_handler(tauri::generate_handler![])
        .build(tauri::generate_context!())
        .expect("error building Tauri");

    // Run and on Exit make sure to kill the backend
    let exit_handle = child_handle.clone();
    app.run(move |_app_handle, event| {
        if let RunEvent::Exit = event {
            if let Some(mut child) = exit_handle.lock().unwrap().take() {
                match child.kill() {
                    Ok(()) => {
                        log::info!("Backend terminated");
                    }
                    Err(e) => {
                        log::error!("Failed to terminate backend: {}", e);
                    }
                }
            }
        }
    });
}
