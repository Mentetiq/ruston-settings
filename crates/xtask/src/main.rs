//! Сборочные задачи без Node.js: `cargo xtask dist|embed|exe|all`.
//!
//! - `dist`  — собирает WASM-интерфейс (wasm-pack) и раскладывает `dist/`
//!   (index.html, main.js, style.css, assets/, pkg/);
//! - `embed` — `dist` + копирует сборку в `../RustonOS/public/settings`;
//! - `exe`   — `dist` + `cargo build --release -p ruston-settings` и копирует
//!   `ruston-settings.exe` в корень проекта;
//! - `all`   — `dist`, `exe` и `embed`.

use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

fn main() {
    if let Err(err) = run() {
        eprintln!("[xtask] ошибка: {err}");
        std::process::exit(1);
    }
}

fn run() -> Result<(), String> {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .and_then(Path::parent)
        .ok_or("не удалось определить корень проекта")?
        .to_path_buf();
    let command = std::env::args().nth(1).unwrap_or_else(|| "help".to_owned());
    match command.as_str() {
        "dist" => build_dist(&root),
        "embed" => {
            build_dist(&root)?;
            embed_into_rustonos(&root)
        }
        "exe" => {
            build_dist(&root)?;
            build_exe(&root)
        }
        "all" => {
            build_dist(&root)?;
            build_exe(&root)?;
            embed_into_rustonos(&root)
        }
        _ => {
            println!("cargo xtask dist|embed|exe|all");
            Ok(())
        }
    }
}

fn run_tool(program: &str, args: &[&str], cwd: &Path) -> Result<(), String> {
    let status = Command::new(program)
        .args(args)
        .current_dir(cwd)
        .status()
        .map_err(|e| format!("не удалось запустить {program}: {e}"))?;
    if status.success() {
        Ok(())
    } else {
        Err(format!(
            "{program} {} завершился с ошибкой: {status}",
            args.join(" ")
        ))
    }
}

fn copy_dir(from: &Path, to: &Path) -> Result<(), String> {
    fs::create_dir_all(to).map_err(|e| format!("{}: {e}", to.display()))?;
    for entry in fs::read_dir(from).map_err(|e| format!("{}: {e}", from.display()))? {
        let entry = entry.map_err(|e| e.to_string())?;
        let path = entry.path();
        let target = to.join(entry.file_name());
        if path.is_dir() {
            copy_dir(&path, &target)?;
        } else {
            fs::copy(&path, &target)
                .map_err(|e| format!("{} -> {}: {e}", path.display(), target.display()))?;
        }
    }
    Ok(())
}

fn build_dist(root: &Path) -> Result<(), String> {
    let dist = root.join("dist");
    if dist.exists() {
        fs::remove_dir_all(&dist).map_err(|e| format!("{}: {e}", dist.display()))?;
    }
    copy_dir(&root.join("frontend"), &dist)?;
    println!("[xtask] frontend -> dist");
    run_tool(
        "wasm-pack",
        &[
            "build",
            "crates/settings-app",
            "--target",
            "web",
            "--release",
            "--out-dir",
            "../../dist/pkg",
            "--out-name",
            "settings_app",
        ],
        root,
    )?;
    println!("[xtask] WASM-интерфейс собран в dist/pkg");
    Ok(())
}

fn build_exe(root: &Path) -> Result<(), String> {
    run_tool(
        "cargo",
        &["build", "--release", "-p", "ruston-settings"],
        root,
    )?;
    let target = root
        .join("target")
        .join("release")
        .join("ruston-settings.exe");
    let dest = root.join("Ruston-Settings.exe");
    fs::copy(&target, &dest).map_err(|e| format!("{}: {e}", dest.display()))?;
    println!("[xtask] exe: {}", dest.display());
    Ok(())
}

fn embed_into_rustonos(root: &Path) -> Result<(), String> {
    let Some(parent) = root.parent() else {
        return Err("нет родительской папки для RustonOS".into());
    };
    let dest: PathBuf = parent.join("RustonOS").join("public").join("settings");
    if dest.exists() {
        fs::remove_dir_all(&dest).map_err(|e| format!("{}: {e}", dest.display()))?;
    }
    copy_dir(&root.join("dist"), &dest)?;
    println!("[xtask] сборка скопирована в {}", dest.display());
    Ok(())
}
