//! Мост к платформе: Tauri IPC (в exe), localStorage (в браузере и встроенном
//! iframe RustonOS), пользовательские обои/шрифт, файлы, окно, postMessage.

use base64::Engine;
use js_sys::{Array, Function, Object, Promise, Reflect};
use ruston_settings_core::Settings;
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use wasm_bindgen::{JsCast, JsValue};
use wasm_bindgen_futures::JsFuture;

const LS_SETTINGS: &str = "ruston-settings";
const LS_WALLPAPER: &str = "ruston-custom-wallpaper";
const LS_FONT: &str = "ruston-custom-font";
const KEY_CLOCK_SETTINGS: &str = "rustonos.clock.settings.v1";

fn js_err(value: JsValue) -> String {
    value
        .as_string()
        .or_else(|| {
            Reflect::get(&value, &"message".into())
                .ok()
                .and_then(|m| m.as_string())
        })
        .unwrap_or_else(|| "ошибка JavaScript".to_owned())
}

/// Ключ настроек Rust Clock (`{"schema":1,"zone":"…"}`) — тот же, что читает
/// `RustonOS/crates/clock-app/src/runtime.rs`.
pub fn write_clock_zone(zone: Option<&str>) {
    let zone = zone.filter(|z| !z.is_empty());
    if let Ok(raw) = serde_json::to_string(&json!({ "schema": 1, "zone": zone })) {
        ls_set(KEY_CLOCK_SETTINGS, &raw);
    }
}

pub fn is_tauri() -> bool {
    web_sys::window().is_some_and(|w| {
        Reflect::has(&JsValue::from(w), &"__TAURI_INTERNALS__".into()).unwrap_or(false)
    })
}

fn ls_get(key: &str) -> Option<String> {
    web_sys::window()?
        .local_storage()
        .ok()??
        .get_item(key)
        .ok()??
        .into()
}

fn ls_set(key: &str, value: &str) {
    if let Some(storage) = web_sys::window().and_then(|w| w.local_storage().ok().flatten()) {
        let _ = storage.set_item(key, value);
    }
}

fn ls_remove(key: &str) {
    if let Some(storage) = web_sys::window().and_then(|w| w.local_storage().ok().flatten()) {
        let _ = storage.remove_item(key);
    }
}

fn serde_err(err: serde_wasm_bindgen::Error) -> String {
    err.to_string()
}

fn value_err(err: serde_json::Error) -> String {
    err.to_string()
}

/// Сериализует JSON в обычные JS-объекты (а не в `Map`), чтобы `postMessage` и
/// Tauri IPC видели привычные `{ type, payload }`.
fn to_js(value: &Value) -> Result<JsValue, serde_wasm_bindgen::Error> {
    value.serialize(&serde_wasm_bindgen::Serializer::new().serialize_maps_as_objects(true))
}

async fn invoke(cmd: &str, args: Value) -> Result<Value, String> {
    let window = web_sys::window().ok_or("нет окна")?;
    let internals =
        Reflect::get(&JsValue::from(window), &"__TAURI_INTERNALS__".into()).map_err(js_err)?;
    let invoke_fn = Reflect::get(&internals, &"invoke".into())
        .map_err(js_err)?
        .dyn_into::<Function>()
        .map_err(|_| "Tauri invoke недоступен")?;
    let args_js = to_js(&args).map_err(serde_err)?;
    let promise = invoke_fn
        .call2(&internals, &JsValue::from_str(cmd), &args_js)
        .map_err(js_err)?;
    let value = JsFuture::from(Promise::from(promise))
        .await
        .map_err(js_err)?;
    serde_wasm_bindgen::from_value(value).map_err(serde_err)
}

fn invoke_ignore(cmd: &str, args: Value) {
    let cmd = cmd.to_owned();
    wasm_bindgen_futures::spawn_local(async move {
        let _ = invoke(&cmd, args).await;
    });
}

// ------------------------------------------------------------------ настройки

pub async fn load_settings() -> Option<Value> {
    if is_tauri() {
        invoke("load_settings", json!({}))
            .await
            .ok()
            .filter(|v| !v.is_null())
    } else {
        ls_get(LS_SETTINGS).and_then(|raw| serde_json::from_str(&raw).ok())
    }
}

pub async fn save_settings(settings: &Settings) -> Result<(), String> {
    if is_tauri() {
        let value = serde_json::to_value(settings).map_err(|e| e.to_string())?;
        invoke("save_settings", json!({ "settings": value }))
            .await
            .map(|_| ())
    } else {
        let raw = serde_json::to_string(settings).map_err(|e| e.to_string())?;
        ls_set(LS_SETTINGS, &raw);
        Ok(())
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "camelCase", default)]
pub struct SystemInfo {
    pub app_version: String,
    pub os: String,
    pub arch: String,
    pub hostname: String,
    pub cpus: u32,
    pub settings_path: String,
}

pub async fn system_info() -> SystemInfo {
    if is_tauri() {
        let args = json!({});
        if let Ok(info) = invoke("system_info", args).await {
            if let Ok(parsed) = serde_json::from_value::<SystemInfo>(info) {
                return parsed;
            }
        }
    }
    let navigator =
        web_sys::window().and_then(|w| Reflect::get(&JsValue::from(w), &"navigator".into()).ok());
    let cpus = navigator
        .as_ref()
        .and_then(|n| Reflect::get(n, &"hardwareConcurrency".into()).ok())
        .and_then(|v| v.as_f64())
        .unwrap_or(0.0) as u32;
    let ua = navigator
        .as_ref()
        .and_then(|n| Reflect::get(n, &"userAgent".into()).ok())
        .and_then(|v| v.as_string())
        .unwrap_or_default();
    let os = if ua.contains("Windows") {
        "Windows"
    } else if ua.contains("Mac") {
        "macOS"
    } else if ua.contains("Linux") {
        "Linux"
    } else {
        "Unknown"
    };
    SystemInfo {
        app_version: "0.1.0".into(),
        os: os.into(),
        arch: "x86_64".into(),
        hostname: "preview".into(),
        cpus,
        settings_path: "localStorage → ruston-settings".into(),
    }
}

pub async fn export_settings(settings: &Settings) -> Result<String, String> {
    if is_tauri() {
        let value = serde_json::to_value(settings).map_err(|e| e.to_string())?;
        let path = invoke("export_settings", json!({ "settings": value })).await?;
        serde_json::from_value::<String>(path).map_err(value_err)
    } else {
        let raw = serde_json::to_string_pretty(settings).map_err(|e| e.to_string())?;
        download_json(&raw)?;
        Ok("ruston-settings-backup.json".into())
    }
}

pub async fn import_settings() -> Result<Value, String> {
    if is_tauri() {
        invoke("import_settings", json!({})).await
    } else {
        ls_get(LS_SETTINGS)
            .and_then(|raw| serde_json::from_str(&raw).ok())
            .ok_or_else(|| "Нет сохранённых настроек в localStorage".into())
    }
}

fn download_json(raw: &str) -> Result<(), String> {
    let window = web_sys::window().ok_or("нет окна")?;
    let document = window.document().ok_or("нет document")?;
    let parts = Array::new();
    parts.push(&JsValue::from_str(raw));
    let opts = Object::new();
    let _ = Reflect::set(
        &opts,
        &"type".into(),
        &JsValue::from_str("application/json"),
    );
    let blob_ctor = Reflect::get(&JsValue::from(window.clone()), &"Blob".into())
        .map_err(js_err)?
        .dyn_into::<Function>()
        .map_err(|_| "нет конструктора Blob")?;
    let blob = Reflect::construct(&blob_ctor, &Array::of2(&parts, &opts)).map_err(js_err)?;
    let url_obj = Reflect::get(&JsValue::from(window), &"URL".into()).map_err(js_err)?;
    let create = Reflect::get(&url_obj, &"createObjectURL".into())
        .map_err(js_err)?
        .dyn_into::<Function>()
        .map_err(|_| "нет URL.createObjectURL")?;
    let href = create.call1(&url_obj, &blob).map_err(js_err)?;
    let anchor = document
        .create_element("a")
        .map_err(js_err)?
        .dyn_into::<web_sys::HtmlAnchorElement>()
        .map_err(|_| "не ссылка")?;
    anchor.set_href(href.as_string().unwrap_or_default().as_str());
    anchor.set_download("ruston-settings-backup.json");
    anchor.click();
    Ok(())
}

// --------------------------------------------------- обои и шрифт (data URL)

pub async fn load_custom_wallpaper() -> Option<String> {
    if is_tauri() {
        invoke("load_custom_wallpaper", json!({}))
            .await
            .ok()
            .and_then(|v| v.as_str().map(str::to_owned))
    } else {
        ls_get(LS_WALLPAPER)
    }
}

pub async fn save_custom_wallpaper(data_url: &str) -> Result<(), String> {
    if is_tauri() {
        invoke("save_custom_wallpaper", json!({ "dataUrl": data_url }))
            .await
            .map(|_| ())
    } else {
        ls_set(LS_WALLPAPER, data_url);
        Ok(())
    }
}

pub async fn clear_custom_wallpaper() -> Result<(), String> {
    if is_tauri() {
        invoke("clear_custom_wallpaper", json!({}))
            .await
            .map(|_| ())
    } else {
        ls_remove(LS_WALLPAPER);
        Ok(())
    }
}

pub async fn load_custom_font() -> Option<String> {
    if is_tauri() {
        invoke("load_custom_font", json!({}))
            .await
            .ok()
            .and_then(|v| v.as_str().map(str::to_owned))
    } else {
        ls_get(LS_FONT)
    }
}

pub async fn save_custom_font(data_url: &str) -> Result<(), String> {
    if is_tauri() {
        invoke("save_custom_font", json!({ "dataUrl": data_url }))
            .await
            .map(|_| ())
    } else {
        ls_set(LS_FONT, data_url);
        Ok(())
    }
}

pub async fn clear_custom_font() -> Result<(), String> {
    if is_tauri() {
        invoke("clear_custom_font", json!({})).await.map(|_| ())
    } else {
        ls_remove(LS_FONT);
        Ok(())
    }
}

/// Читает выбранный пользователем файл в data URL (base64).
pub async fn file_to_data_url(file: &web_sys::File) -> Result<String, String> {
    let mime = file.type_();
    let mime = if mime.is_empty() {
        "application/octet-stream".to_owned()
    } else {
        mime
    };
    let buffer = JsFuture::from(file.array_buffer()).await.map_err(js_err)?;
    let bytes = js_sys::Uint8Array::new(&buffer).to_vec();
    let body = base64::engine::general_purpose::STANDARD.encode(bytes);
    Ok(format!("data:{mime};base64,{body}"))
}

/// Регистрирует загруженный шрифт в документе под именем `RustonCustom`.
pub async fn register_custom_font(data_url: &str) -> Result<(), String> {
    let window = JsValue::from(web_sys::window().ok_or("нет окна")?);
    let ctor = Reflect::get(&window, &"FontFace".into())
        .map_err(js_err)?
        .dyn_into::<Function>()
        .map_err(|_| "FontFace API недоступен")?;
    let source = format!("url(\"{data_url}\")");
    let face = Reflect::construct(
        &ctor,
        &Array::of2(
            &JsValue::from_str("RustonCustom"),
            &JsValue::from_str(&source),
        ),
    )
    .map_err(js_err)?;
    let load = Reflect::get(&face, &"load".into())
        .map_err(js_err)?
        .dyn_into::<Function>()
        .map_err(|_| "FontFace.load недоступен")?;
    JsFuture::from(Promise::from(load.call0(&face).map_err(js_err)?))
        .await
        .map_err(js_err)?;
    let document = Reflect::get(&window, &"document".into()).map_err(js_err)?;
    let fonts = Reflect::get(&document, &"fonts".into()).map_err(js_err)?;
    let add = Reflect::get(&fonts, &"add".into())
        .map_err(js_err)?
        .dyn_into::<Function>()
        .map_err(|_| "document.fonts.add недоступен")?;
    add.call1(&fonts, &face).map_err(js_err)?;
    Ok(())
}

/// Средняя яркость картинки (0 — чёрная, 1 — белая) для адаптивного контраста.
pub async fn wallpaper_luminance(data_url: &str) -> Option<f64> {
    let window = web_sys::window()?;
    let document = window.document()?;
    let image = web_sys::HtmlImageElement::new().ok()?;
    image.set_src(data_url);
    JsFuture::from(image.decode()).await.ok()?;
    let canvas: web_sys::HtmlCanvasElement =
        document.create_element("canvas").ok()?.dyn_into().ok()?;
    canvas.set_width(32);
    canvas.set_height(32);
    let ctx = canvas
        .get_context("2d")
        .ok()??
        .dyn_into::<web_sys::CanvasRenderingContext2d>()
        .ok()?;
    ctx.draw_image_with_html_image_element_and_dw_and_dh(&image, 0.0, 0.0, 32.0, 32.0)
        .ok()?;
    let pixels = ctx.get_image_data(0.0, 0.0, 32.0, 32.0).ok()?.data();
    let mut sum = 0.0;
    let mut count = 0u32;
    for chunk in pixels.chunks_exact(4) {
        sum += (0.2126 * f64::from(chunk[0])
            + 0.7152 * f64::from(chunk[1])
            + 0.0722 * f64::from(chunk[2]))
            / 255.0;
        count += 1;
    }
    (count > 0).then(|| sum / f64::from(count))
}

// -------------------------------------------------------------- окно и время

pub fn win_minimize() {
    invoke_ignore("win_minimize", json!({}));
}

pub fn win_close() {
    invoke_ignore("win_close", json!({}));
}

/// Открыть ссылку в системном браузере (в exe — через Tauri-команду, в
/// веб-оболочке ссылка открывается обычным `target=_blank`).
pub fn open_external(url: &str) {
    invoke_ignore("open_external", json!({ "url": url }));
}

/// Попросить оболочку RustonOS открыть мастер настройки (`apps` — только
/// выбор приложений, `full` — приветствие с начала).
pub fn post_setup(mode: &str) {
    post_to_parent(&json!({ "type": "ruston-settings:setup", "mode": mode }));
}

/// Полный сброс системы: оболочка чистит localStorage/sessionStorage/кэши и
/// перезагружается — стартует Welcome с выбором приложений с нуля.
pub fn post_reset() {
    post_to_parent(&json!({ "type": "ruston-settings:reset" }));
}

pub fn win_start_dragging() {
    invoke_ignore("win_start_dragging", json!({}));
}

pub fn win_toggle_maximize() {
    invoke_ignore("win_toggle_maximize", json!({}));
}

pub fn win_is_maximized(callback: impl FnOnce(bool) + 'static) {
    wasm_bindgen_futures::spawn_local(async move {
        if let Ok(value) = invoke("win_is_maximized", json!({})).await {
            callback(value.as_bool().unwrap_or(false));
        }
    });
}

pub fn now_ms() -> i64 {
    js_sys::Date::now() as i64
}

/// Системная тема «светлая» (prefers-color-scheme: light).
pub fn prefers_light() -> bool {
    let Some(window) = web_sys::window() else {
        return false;
    };
    let window: JsValue = window.into();
    let Ok(media) = Reflect::get(&window, &"matchMedia".into())
        .and_then(|f| f.dyn_into::<Function>().map_err(|_| JsValue::UNDEFINED))
    else {
        return false;
    };
    let Ok(query) = media.call1(&window, &JsValue::from_str("(prefers-color-scheme: light)"))
    else {
        return false;
    };
    Reflect::get(&query, &"matches".into())
        .ok()
        .and_then(|v| v.as_bool())
        .unwrap_or(false)
}

/// Смещение системного часового пояса в минутах от UTC (Москва: +180).
pub fn system_offset_min() -> i32 {
    -(js_sys::Date::new_0().get_timezone_offset() as i32)
}

// -------------------------------------------------------------- postMessage

/// true, когда Settings открыт как iframe внутри окна RustonOS.
pub fn is_embedded() -> bool {
    web_sys::window()
        .and_then(|w| w.location().search().ok())
        .is_some_and(|search| search.contains("embed=1"))
}

fn target_origin() -> String {
    let origin = web_sys::window()
        .and_then(|w| w.location().origin().ok())
        .unwrap_or_default();
    if origin.is_empty() || origin == "null" {
        "*".into()
    } else {
        origin
    }
}

pub fn post_to_parent(message: &Value) {
    let Some(window) = web_sys::window() else {
        return;
    };
    let Ok(Some(parent)) = window.parent() else {
        return;
    };
    let Ok(value) = to_js(message) else {
        return;
    };
    let _ = parent.post_message(&value, &target_origin());
}
