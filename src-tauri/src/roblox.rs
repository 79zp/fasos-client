use std::{env, fs, path::{Path, PathBuf}, process::Command};
use sysinfo::{ProcessesToUpdate, System};
use tauri::{AppHandle, Manager};

const FLAGS: &str = r#"{
  "DFIntCSGLevelOfDetailSwitchingDistance": "0",
  "DFIntCSGLevelOfDetailSwitchingDistanceL12": "0",
  "DFIntCSGLevelOfDetailSwitchingDistanceL23": "0",
  "DFIntCSGLevelOfDetailSwitchingDistanceL34": "0",
  "DFFlagTextureQualityOverrideEnabled": "True",
  "DFIntTextureQualityOverride": "0",
  "FIntDebugForceMSAASamples": "1",
  "DFFlagDisableDPIScale": "True",
  "FFlagDebugSkyGray": "True",
  "DFFlagDebugPauseVoxelizer": "True",
  "DFIntDebugFRMQualityLevelOverride": "1",
  "FIntFRMMaxGrassDistance": "0",
  "FIntFRMMinGrassDistance": "0"
}"#;

fn find() -> Option<PathBuf> {
    ["LOCALAPPDATA", "ProgramFiles(x86)", "ProgramFiles"].iter()
        .filter_map(|v| env::var_os(v))
        .filter_map(|b| fs::read_dir(PathBuf::from(b).join("Roblox").join("Versions")).ok())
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

fn flags(exe: &Path, potato: bool) -> std::io::Result<()> {
    let dir = exe.with_file_name("ClientSettings");
    let file = dir.join("ClientAppSettings.json");
    let bak = dir.join("faso.bak");
    if potato {
        fs::create_dir_all(&dir)?;
        if !bak.exists() { fs::write(&bak, fs::read(&file).unwrap_or_default())?; }
        fs::write(file, FLAGS)?;
    } else if bak.exists() {
        let old = fs::read(&bak)?;
        if old.is_empty() { let _ = fs::remove_file(file); } else { fs::write(file, old)?; }
        fs::remove_file(bak)?;
    }
    Ok(())
}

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
pub fn play(app: AppHandle, experience: String) -> Result<(), String> {
    let exe = find().ok_or("No encontré Roblox. Instalalo desde roblox.com.")?;
    if running() { return Err("Roblox ya está abierto.".into()); }
    let url = if experience.trim().is_empty() {
        "roblox://".to_string()
    } else {
        let id = place_id(&experience).ok_or("Link o ID inválido.")?;
        format!("roblox://experiences/start?placeId={id}")
    };
    let potato = app.path().app_config_dir().ok()
        .and_then(|d| fs::read_to_string(d.join("profile")).ok())
        .is_some_and(|p| p == "potato");
    flags(&exe, potato).map_err(|e| e.to_string())?;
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
