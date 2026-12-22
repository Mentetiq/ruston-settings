//! Нативная оболочка Tauri для Ruston Settings. Весь интерфейс — Rust/WASM
//! (`crates/settings-app`), эта программа даёт файловое хранилище настроек,
//! пользовательских обоев и шрифтов, сведения о системе и управление окном.
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use serde::Serialize;
use serde_json::Value;
use std::fs;
use std::path::PathBuf;
use tauri::Manager;

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct SystemInfo {
    app_version: String,
    os: &'static str,
    arch: &'static str,
    hostname: String,
    cpus: usize,
    settings_path: String,
}

fn settings_dir(app: &tauri::AppHandle) -> Result<PathBuf, String> {
    let base = app.path().config_dir().map_err(|e| e.to_string())?;
    #[cfg(target_os = "linux")]
    let dir = base.join("rustonos");
    #[cfg(not(target_os = "linux"))]
    let dir = base.join("Ruston").join("Settings");
    fs::create_dir_all(&dir).map_err(|e| e.to_string())?;
    Ok(dir)
}

fn settings_file(app: &tauri::AppHandle) -> Result<PathBuf, String> {
    Ok(settings_dir(app)?.join("settings.json"))
}

fn hostname() -> String {
    if let Ok(h) = std::env::var("COMPUTERNAME") {
        if !h.trim().is_empty() {
            return h;
        }
    }
    if let Ok(h) = std::env::var("HOSTNAME") {
        if !h.trim().is_empty() {
            return h;
        }
    }
    if let Ok(h) = fs::read_to_string("/etc/hostname") {
        let h = h.trim();
        if !h.is_empty() {
            return h.to_string();
        }
    }
    if let Ok(out) = std::process::Command::new("hostname").output() {
        let h = String::from_utf8_lossy(&out.stdout).trim().to_string();
        if !h.is_empty() {
            return h;
        }
    }
    "unknown".into()
}

fn os_name() -> &'static str {
    match std::env::consts::OS {
        "windows" => "Windows",
        "linux" => "Linux",
        "macos" => "macOS",
        other => other,
    }
}

#[tauri::command]
fn load_settings(app: tauri::AppHandle) -> Result<Option<Value>, String> {
    let path = settings_file(&app)?;
    if !path.exists() {
        return Ok(None);
    }
    let text = fs::read_to_string(&path).map_err(|e| e.to_string())?;
    let value: Value = serde_json::from_str(&text).map_err(|e| e.to_string())?;
    Ok(Some(value))
}

#[tauri::command]
fn save_settings(app: tauri::AppHandle, settings: Value) -> Result<(), String> {
    let path = settings_file(&app)?;
    let text = serde_json::to_string_pretty(&settings).map_err(|e| e.to_string())?;
    fs::write(&path, text).map_err(|e| e.to_string())
}

#[tauri::command]
fn system_info(app: tauri::AppHandle) -> Result<SystemInfo, String> {
    let path = settings_file(&app)?;
    Ok(SystemInfo {
        app_version: app.package_info().version.to_string(),
        os: os_name(),
        arch: std::env::consts::ARCH,
        hostname: hostname(),
        cpus: std::thread::available_parallelism()
            .map(|n| n.get())
            .unwrap_or(0),
        settings_path: path.to_string_lossy().into_owned(),
    })
}

fn backup_file(app: &tauri::AppHandle) -> Result<PathBuf, String> {
    let dir = app
        .path()
        .download_dir()
        .or_else(|_| app.path().home_dir())
        .map_err(|e| e.to_string())?;
    fs::create_dir_all(&dir).map_err(|e| e.to_string())?;
    Ok(dir.join("ruston-settings-backup.json"))
}

#[tauri::command]
fn export_settings(app: tauri::AppHandle, settings: Value) -> Result<String, String> {
    let path = backup_file(&app)?;
    let text = serde_json::to_string_pretty(&settings).map_err(|e| e.to_string())?;
    fs::write(&path, text).map_err(|e| e.to_string())?;
    Ok(path.to_string_lossy().into_owned())
}

#[tauri::command]
fn import_settings(app: tauri::AppHandle) -> Result<Value, String> {
    let path = backup_file(&app)?;
    let text = fs::read_to_string(&path)
        .map_err(|e| format!("Не удалось прочитать {}: {e}", path.display()))?;
    let value: Value = serde_json::from_str(&text).map_err(|e| format!("Файл повреждён: {e}"))?;
    if !value.is_object() {
        return Err("Файл настроек должен содержать JSON-объект".into());
    }
    Ok(value)
}

fn data_file(app: &tauri::AppHandle, name: &str) -> Result<PathBuf, String> {
    Ok(settings_dir(app)?.join(name))
}

fn save_data_url(
    app: &tauri::AppHandle,
    file: &str,
    data_url: &str,
    max_len: usize,
) -> Result<(), String> {
    if !data_url.starts_with("data:") || !data_url.contains("base64,") {
        return Err("Нужен файл в формате data URL".into());
    }
    if data_url.len() > max_len {
        return Err("Файл слишком большой".into());
    }
    fs::write(data_file(app, file)?, data_url).map_err(|e| e.to_string())
}

fn load_data_url(app: &tauri::AppHandle, file: &str) -> Result<Option<String>, String> {
    let path = data_file(app, file)?;
    if !path.exists() {
        return Ok(None);
    }
    let data = fs::read_to_string(&path).map_err(|e| e.to_string())?;
    if data.starts_with("data:") && data.contains("base64,") {
        Ok(Some(data))
    } else {
        Ok(None)
    }
}

fn clear_data_url(app: &tauri::AppHandle, file: &str) -> Result<(), String> {
    let path = data_file(app, file)?;
    if path.exists() {
        fs::remove_file(&path).map_err(|e| e.to_string())?;
    }
    Ok(())
}

#[tauri::command]
fn load_custom_wallpaper(app: tauri::AppHandle) -> Result<Option<String>, String> {
    load_data_url(&app, "custom-wallpaper.txt")
}

#[tauri::command]
fn save_custom_wallpaper(app: tauri::AppHandle, data_url: String) -> Result<(), String> {
    if !data_url.starts_with("data:image/") {
        return Err("Нужен файл изображения (PNG, JPG, WebP или GIF)".into());
    }
    save_data_url(&app, "custom-wallpaper.txt", &data_url, 45 * 1024 * 1024)
}

#[tauri::command]
fn clear_custom_wallpaper(app: tauri::AppHandle) -> Result<(), String> {
    clear_data_url(&app, "custom-wallpaper.txt")
}

#[tauri::command]
fn load_custom_font(app: tauri::AppHandle) -> Result<Option<String>, String> {
    load_data_url(&app, "custom-font.txt")
}

#[tauri::command]
fn save_custom_font(app: tauri::AppHandle, data_url: String) -> Result<(), String> {
    save_data_url(&app, "custom-font.txt", &data_url, 40 * 1024 * 1024)
}

#[tauri::command]
fn clear_custom_font(app: tauri::AppHandle) -> Result<(), String> {
    clear_data_url(&app, "custom-font.txt")
}

#[tauri::command]
fn win_minimize(window: tauri::Window) -> Result<(), String> {
    window.minimize().map_err(|e| e.to_string())
}

#[tauri::command]
fn win_close(window: tauri::Window) -> Result<(), String> {
    window.close().map_err(|e| e.to_string())
}

#[tauri::command]
fn open_external(url: String) -> Result<(), String> {
    let url = url.trim();
    let allowed = url.starts_with("https://") || url.starts_with("http://");
    let clean = url.len() <= 512
        && url
            .chars()
            .all(|c| !c.is_control() && !c.is_whitespace() && c != '"' && c != '\'');
    if !allowed || !clean {
        return Err("Недопустимая ссылка".into());
    }
    #[cfg(target_os = "windows")]
    let program = ("rundll32", vec!["url.dll,FileProtocolHandler", url]);
    #[cfg(target_os = "macos")]
    let program = ("open", vec![url]);
    #[cfg(all(unix, not(target_os = "macos")))]
    let program = ("xdg-open", vec![url]);
    #[cfg(not(any(target_os = "windows", target_os = "macos", unix)))]
    let program = ("", vec![]);
    if program.0.is_empty() {
        return Err("Открытие ссылок не поддерживается на этой платформе".into());
    }
    std::process::Command::new(program.0)
        .args(program.1)
        .spawn()
        .map(|_| ())
        .map_err(|e| e.to_string())
}

#[tauri::command]
fn win_start_dragging(window: tauri::Window) -> Result<(), String> {
    window.start_dragging().map_err(|e| e.to_string())
}

#[tauri::command]
fn win_toggle_maximize(window: tauri::Window) -> Result<(), String> {
    let result = if window.is_maximized().unwrap_or(false) {
        window.unmaximize()
    } else {
        window.maximize()
    };
    result.map_err(|e| e.to_string())
}

#[tauri::command]
fn win_is_maximized(window: tauri::Window) -> bool {
    window.is_maximized().unwrap_or(false)
}

fn main() {
    tauri::Builder::default()
        .invoke_handler(tauri::generate_handler![
            load_settings,
            save_settings,
            system_info,
            export_settings,
            import_settings,
            load_custom_wallpaper,
            save_custom_wallpaper,
            clear_custom_wallpaper,
            load_custom_font,
            save_custom_font,
            clear_custom_font,
            win_minimize,
            win_close,
            open_external,
            win_start_dragging,
            win_toggle_maximize,
            win_is_maximized
        ])
        .run(tauri::generate_context!())
        .expect("error while running Ruston Settings");
}
