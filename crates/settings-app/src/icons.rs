//! Минимальный набор SVG-иконок (24×24, stroke=currentColor), чтобы интерфейс
//! не зависел от внешних иконных шрифтов и JS-библиотек.

use leptos::prelude::*;

fn body(name: &str) -> &'static str {
    match name {
        "github" => {
            "<path fill='currentColor' stroke='none' d='M12 .5C5.73.5.5 5.73.5 12c0 5.08 3.29 9.39 7.86 10.91.58.11.79-.25.79-.56 0-.28-.01-1.02-.02-2-3.2.7-3.88-1.54-3.88-1.54-.53-1.33-1.28-1.68-1.28-1.68-1.05-.72.08-.71.08-.71 1.16.08 1.77 1.19 1.77 1.19 1.03 1.77 2.7 1.26 3.36.96.1-.75.4-1.26.73-1.55-2.55-.29-5.23-1.28-5.23-5.7 0-1.26.45-2.29 1.19-3.1-.12-.29-.52-1.46.11-3.05 0 0 .97-.31 3.18 1.18a11.1 11.1 0 0 1 5.8 0c2.2-1.49 3.17-1.18 3.17-1.18.63 1.59.23 2.76.12 3.05.74.81 1.18 1.84 1.18 3.1 0 4.43-2.69 5.41-5.25 5.7.41.35.78 1.04.78 2.1 0 1.52-.01 2.75-.01 3.12 0 .31.21.68.8.56A11.5 11.5 0 0 0 23.5 12C23.5 5.73 18.27.5 12 .5z'/>"
        }
        "palette" => {
            "<circle cx='13.5' cy='6.5' r='1' fill='currentColor' stroke='none'/><circle cx='17.5' cy='10.5' r='1' fill='currentColor' stroke='none'/><circle cx='8.5' cy='7.5' r='1' fill='currentColor' stroke='none'/><circle cx='6.5' cy='12.5' r='1' fill='currentColor' stroke='none'/><path d='M12 2a10 10 0 0 0 0 20 2 2 0 0 0 2-2v-1a2 2 0 0 1 2-2h1a5 5 0 0 0 5-5 10 10 0 0 0-10-10z'/>"
        }
        "layout-grid" => {
            "<rect x='3' y='3' width='7' height='7' rx='1'/><rect x='14' y='3' width='7' height='7' rx='1'/><rect x='3' y='14' width='7' height='7' rx='1'/><rect x='14' y='14' width='7' height='7' rx='1'/>"
        }
        "panel-bottom" => {
            "<rect x='3' y='3' width='18' height='18' rx='2'/><path d='M3 15h18'/><path d='M7 18h.01M11 18h.01'/>"
        }
        "monitor" => "<rect x='2' y='3' width='20' height='14' rx='2'/><path d='M8 21h8M12 17v4'/>",
        "volume" => {
            "<path d='M11 5 6 9H2v6h4l5 4z'/><path d='M15.5 8.5a5 5 0 0 1 0 7'/><path d='M18.5 5.5a9 9 0 0 1 0 13'/>"
        }
        "globe" => {
            "<circle cx='12' cy='12' r='10'/><path d='M2 12h20'/><path d='M12 2a15 15 0 0 1 0 20a15 15 0 0 1 0-20z'/>"
        }
        "package" => {
            "<path d='M21 8a2 2 0 0 0-1-1.7l-7-4a2 2 0 0 0-2 0l-7 4A2 2 0 0 0 3 8v8a2 2 0 0 0 1 1.7l7 4a2 2 0 0 0 2 0l7-4A2 2 0 0 0 21 16Z'/><path d='m3.3 7 8.7 5 8.7-5'/><path d='M12 22V12'/>"
        }
        "bell" => {
            "<path d='M6 8a6 6 0 0 1 12 0c0 7 3 9 3 9H3s3-2 3-9'/><path d='M10.3 21a1.94 1.94 0 0 0 3.4 0'/>"
        }
        "clock" => "<circle cx='12' cy='12' r='10'/><path d='M12 6v6l4 2'/>",
        "lock" => {
            "<rect x='3' y='11' width='18' height='11' rx='2'/><path d='M7 11V7a5 5 0 0 1 10 0v4'/><circle cx='12' cy='16' r='1' fill='currentColor'/>"
        }
        "info" => "<circle cx='12' cy='12' r='10'/><path d='M12 16v-4M12 8h.01'/>",
        "rotate-ccw" => {
            "<path d='M3 12a9 9 0 1 0 9-9 9.75 9.75 0 0 0-6.74 2.74L3 8'/><path d='M3 3v5h5'/>"
        }
        "search" => "<circle cx='11' cy='11' r='8'/><path d='m21 21-4.3-4.3'/>",
        "x" => "<path d='M18 6 6 18M6 6l12 12'/>",
        "minus" => "<path d='M5 12h14'/>",
        "square" => "<rect x='4' y='4' width='16' height='16' rx='2'/>",
        "copy" => {
            "<rect x='8' y='8' width='13' height='13' rx='2'/><path d='M4 16V6a2 2 0 0 1 2-2h10'/>"
        }
        "check" => "<path d='M20 6 9 17l-5-5'/>",
        "upload" => {
            "<path d='M21 15v4a2 2 0 0 1-2 2H5a2 2 0 0 1-2-2v-4'/><path d='m17 8-5-5-5 5'/><path d='M12 3v12'/>"
        }
        "download" => {
            "<path d='M21 15v4a2 2 0 0 1-2 2H5a2 2 0 0 1-2-2v-4'/><path d='m7 10 5 5 5-5'/><path d='M12 15V3'/>"
        }
        "trash" => {
            "<path d='M3 6h18'/><path d='M19 6v14a2 2 0 0 1-2 2H7a2 2 0 0 1-2-2V6'/><path d='M8 6V4a2 2 0 0 1 2-2h4a2 2 0 0 1 2 2v2'/><path d='M10 11v6M14 11v6'/>"
        }
        "power" => "<path d='M12 2v10'/><path d='M18.4 6.6a9 9 0 1 1-12.77.04'/>",
        "sun" => {
            "<circle cx='12' cy='12' r='4'/><path d='M12 2v2M12 20v2M4.93 4.93l1.41 1.41M17.66 17.66l1.41 1.41M2 12h2M20 12h2M6.34 17.66l-1.41 1.41M19.07 4.93l-1.41 1.41'/>"
        }
        "folder" => {
            "<path d='M20 20a2 2 0 0 0 2-2V8a2 2 0 0 0-2-2h-7.9a2 2 0 0 1-1.69-.9L9.6 3.9A2 2 0 0 0 7.93 3H4a2 2 0 0 0-2 2v13a2 2 0 0 0 2 2Z'/>"
        }
        "file-text" => {
            "<path d='M15 2H6a2 2 0 0 0-2 2v16a2 2 0 0 0 2 2h12a2 2 0 0 0 2-2V7Z'/><path d='M14 2v4a2 2 0 0 0 2 2h4'/><path d='M10 9H8M16 13H8M16 17H8'/>"
        }
        "code" => "<path d='m16 18 6-6-6-6'/><path d='m8 6-6 6 6 6'/>",
        "terminal" => "<path d='m4 17 6-6-6-6'/><path d='M12 19h8'/>",
        "music" => {
            "<path d='M9 18V5l12-2v13'/><circle cx='6' cy='18' r='3'/><circle cx='18' cy='16' r='3'/>"
        }
        "calculator" => {
            "<rect x='4' y='2' width='16' height='20' rx='2'/><path d='M8 6h8M8 10h.01M12 10h.01M16 10h.01M8 14h.01M12 14h.01M16 14h.01M8 18h.01M12 18h.01M16 18h.01'/>"
        }
        "activity" => "<path d='M22 12h-4l-3 9L9 3l-3 9H2'/>",
        "image" => {
            "<rect x='3' y='3' width='18' height='18' rx='2'/><circle cx='9' cy='9' r='2'/><path d='m21 15-3.086-3.086a2 2 0 0 0-2.828 0L6 21'/>"
        }
        "calendar" => {
            "<rect x='3' y='4' width='18' height='18' rx='2'/><path d='M16 2v4M8 2v4M3 10h18'/>"
        }
        "clapperboard" => {
            "<path d='M20.2 6 3 11l-.9-2.4c-.3-1.1.3-2.2 1.3-2.5l13.5-4c1.1-.3 2.2.3 2.5 1.3Z'/><path d='m6.2 5.3 3.1 3.9M12.4 3.4l3.1 4M3 11h18v8a2 2 0 0 1-2 2H5a2 2 0 0 1-2-2Z'/>"
        }
        "compass" => {
            "<circle cx='12' cy='12' r='10'/><path d='m16.24 7.76-2.12 6.36-6.36 2.12 2.12-6.36z'/>"
        }
        "store" => {
            "<path d='M6 2 3 6v14a2 2 0 0 0 2 2h14a2 2 0 0 0 2-2V6l-3-4Z'/><path d='M3 6h18'/><path d='M16 10a4 4 0 0 1-8 0'/>"
        }
        "settings" => {
            "<path d='M12.22 2h-.44a2 2 0 0 0-2 2v.18a2 2 0 0 1-1 1.73l-.43.25a2 2 0 0 1-2 0l-.15-.08a2 2 0 0 0-2.73.73l-.22.38a2 2 0 0 0 .73 2.73l.15.1a2 2 0 0 1 1 1.72v.51a2 2 0 0 1-1 1.74l-.15.09a2 2 0 0 0-.73 2.73l.22.38a2 2 0 0 0 2.73.73l.15-.08a2 2 0 0 1 2 0l.43.25a2 2 0 0 1 1 1.73V20a2 2 0 0 0 2 2h.44a2 2 0 0 0 2-2v-.18a2 2 0 0 1 1-1.73l.43-.25a2 2 0 0 1 2 0l.15.08a2 2 0 0 0 2.73-.73l.22-.39a2 2 0 0 0-.73-2.73l-.15-.08a2 2 0 0 1-1-1.74v-.5a2 2 0 0 1 1-1.74l.15-.09a2 2 0 0 0 .73-2.73l-.22-.38a2 2 0 0 0-2.73-.73l-.15.08a2 2 0 0 1-2 0l-.43-.25a2 2 0 0 1-1-1.73V4a2 2 0 0 0-2-2z'/><circle cx='12' cy='12' r='3'/>"
        }
        "sparkles" => {
            "<path d='m12 3-1.9 5.8a2 2 0 0 1-1.3 1.3L3 12l5.8 1.9a2 2 0 0 1 1.3 1.3L12 21l1.9-5.8a2 2 0 0 1 1.3-1.3L21 12l-5.8-1.9a2 2 0 0 1-1.3-1.3Z'/>"
        }
        "folder-open" => {
            "<path d='m6 14 1.5-2.9A2 2 0 0 1 9.24 10H20a2 2 0 0 1 1.94 2.5l-1.54 6a2 2 0 0 1-1.95 1.5H4a2 2 0 0 1-2-2V5a2 2 0 0 1 2-2h3.9a2 2 0 0 1 1.69.9l.81 1.2a2 2 0 0 0 1.67.9H18a2 2 0 0 1 2 2v2'/>"
        }
        "camera" => {
            "<path d='M14.5 4h-5L7 7H4a2 2 0 0 0-2 2v9a2 2 0 0 0 2 2h16a2 2 0 0 0 2-2V9a2 2 0 0 0-2-2h-3l-2.5-3z'/><circle cx='12' cy='13' r='3'/>"
        }
        "clipboard-list" => {
            "<rect x='8' y='2' width='8' height='4' rx='1'/><path d='M16 4h2a2 2 0 0 1 2 2v14a2 2 0 0 1-2 2H6a2 2 0 0 1-2-2V6a2 2 0 0 1 2-2h2'/><path d='M12 11h4M12 16h4M8 11h.01M8 16h.01'/>"
        }
        _ => "<circle cx='12' cy='12' r='9'/>",
    }
}

/// Имя иконки по полю `icon` из каталога приложений.
#[must_use]
pub fn catalog_icon(name: &str) -> &'static str {
    match name {
        "settings" => "settings",
        "store" => "store",
        "files" => "folder",
        "browser" => "compass",
        "terminal" => "terminal",
        "sparkle" => "sparkles",
        "code" => "code",
        "notes" => "file-text",
        "music" => "music",
        "calculator" => "calculator",
        "clock" => "clock",
        "monitor" | "activity" => "activity",
        "gallery" => "image",
        "calendar" => "calendar",
        "media" => "clapperboard",
        "paint" => "palette",
        "clipboard" => "clipboard-list",
        "vault" => "lock",
        "archive" => "package",
        "screenshot" => "camera",
        "download" => "download",
        "folder" => "folder-open",
        _ => "package",
    }
}

#[component]
pub fn Icon(name: &'static str, #[prop(optional)] size: u32) -> impl IntoView {
    let px = if size == 0 { 17 } else { size };
    view! {
        <svg
            width=px.to_string()
            height=px.to_string()
            viewBox="0 0 24 24"
            fill="none"
            stroke="currentColor"
            stroke-width="2"
            stroke-linecap="round"
            stroke-linejoin="round"
            aria-hidden="true"
            inner_html=body(name)
        ></svg>
    }
}
