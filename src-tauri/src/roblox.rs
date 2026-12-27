use std::{env, path::PathBuf, process::Command};
use sysinfo::{ProcessesToUpdate, System};

fn find() -> Option<PathBuf> {
    ["LOCALAPPDATA", "ProgramFiles(x86)", "ProgramFiles"].iter()
        .filter_map(|v| env::var_os(v))
        .filter_map(|b| std::fs::read_dir(PathBuf::from(b).join("Roblox").join("Versions")).ok())
        .flatten().flatten()
        .map(|e| e.path().join("RobloxPlayerBeta.exe"))
        .filter(|p| p.is_file())
        .max_by_key(|p| p.metadata().and_then(|m| m.modified()).ok())
}

fn running() -> bool {
    let mut s = System::new();
    s.refresh_processes(ProcessesToUpdate::All, true);
    s.processes().values().any(|p| p.name().eq_ignore_ascii_case("RobloxPlayerBeta.exe"))
}

/// Acepta un ID numérico o un link https://www.roblox.com/games/ID/...
pub fn place_id(input: &str) -> Option<u64> {
    let s = input.trim();
    let s = match s.strip_prefix("https://www.roblox.com/games/") {
        Some(rest) => rest.split(['/', '?']).next()?,
        None => s,
    };
    s.parse().ok().filter(|&n| n > 0)
}

#[tauri::command]
pub fn status() -> Option<String> {
    find().map(|p| p.display().to_string())
}

#[tauri::command]
pub fn play(experience: String) -> Result<(), String> {
    if find().is_none() { return Err("No encontré Roblox. Instalalo desde roblox.com.".into()); }
    if running() { return Err("Roblox ya está abierto.".into()); }
    let url = if experience.trim().is_empty() {
        "roblox://".to_string()
    } else {
        let id = place_id(&experience).ok_or("Link o ID inválido.")?;
        format!("roblox://experiences/start?placeId={id}")
    };
    Command::new("rundll32").args(["url.dll,FileProtocolHandler", &url]).spawn().map(|_| ()).map_err(|e| e.to_string())
}

#[cfg(test)]
mod tests {
    use super::place_id;
    #[test]
    fn valida_entradas() {
        assert_eq!(place_id("123"), Some(123));
        assert_eq!(place_id("https://www.roblox.com/games/456/x"), Some(456));
        assert_eq!(place_id("123 & calc"), None);
        assert_eq!(place_id("0"), None);
    }
}
