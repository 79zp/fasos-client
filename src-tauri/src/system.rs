use std::{fs, path::PathBuf, process::Command, sync::Mutex};
use sysinfo::{ProcessesToUpdate, System};
use tauri::{AppHandle, Manager, State};

#[derive(Default)]
pub struct Monitor(Mutex<System>);

#[derive(serde::Serialize)]
pub struct Stats { cpu: f32, used: u64, total: u64, roblox: u64, own: u64 }

#[tauri::command]
pub fn stats(m: State<Monitor>) -> Result<Stats, String> {
    let mut s = m.0.lock().map_err(|e| e.to_string())?;
    s.refresh_cpu_usage();
    s.refresh_memory();
    s.refresh_processes(ProcessesToUpdate::All, true);
    let own_pid = std::process::id();
    let (mut roblox, mut own) = (0, 0);
    for (pid, p) in s.processes() {
        if p.thread_kind().is_some() { continue; }
        if p.name().eq_ignore_ascii_case("RobloxPlayerBeta.exe") { roblox += p.memory(); }
        // incluye los procesos hijos de WebView2
        if pid.as_u32() == own_pid || p.parent().map(|x| x.as_u32()) == Some(own_pid) { own += p.memory(); }
    }
    Ok(Stats { cpu: s.global_cpu_usage(), used: s.used_memory(), total: s.total_memory(), roblox, own })
}

fn file(app: &AppHandle, name: &str) -> Result<PathBuf, String> {
    let dir = app.path().app_config_dir().map_err(|e| e.to_string())?;
    fs::create_dir_all(&dir).map_err(|e| e.to_string())?;
    Ok(dir.join(name))
}

#[tauri::command]
pub fn load_profile(app: AppHandle) -> String {
    file(&app, "profile").and_then(|f| fs::read_to_string(f).map_err(|e| e.to_string()))
        .unwrap_or_else(|_| "balanced".into())
}

#[tauri::command]
pub fn save_profile(app: AppHandle, profile: String) -> Result<(), String> {
    if !["potato", "low", "balanced"].contains(&profile.as_str()) { return Err("Perfil inválido".into()); }
    fs::write(file(&app, "profile")?, profile).map_err(|e| e.to_string())
}

fn powercfg(args: &[&str]) -> Result<String, String> {
    let mut c = Command::new("powercfg");
    c.args(args);
    #[cfg(windows)]
    { use std::os::windows::process::CommandExt; c.creation_flags(0x0800_0000); }
    let o = c.output().map_err(|e| e.to_string())?;
    if !o.status.success() { return Err("Windows rechazó el cambio de plan de energía.".into()); }
    Ok(String::from_utf8_lossy(&o.stdout).into_owned())
}

fn guid(text: &str) -> Option<&str> {
    text.split_whitespace().find(|w| w.len() == 36 && w.matches('-').count() == 4)
}

#[tauri::command]
pub fn boost(app: AppHandle) -> Result<(), String> {
    let backup = file(&app, "power.bak")?;
    if !backup.exists() {
        let out = powercfg(&["/getactivescheme"])?;
        fs::write(&backup, guid(&out).ok_or("No pude leer el plan actual.")?).map_err(|e| e.to_string())?;
    }
    powercfg(&["/setactive", "8c5e7fda-e8bf-4a96-9a85-a6e23a8c635c"]).map(|_| ())
}

#[tauri::command]
pub fn restore(app: AppHandle) -> Result<(), String> {
    let backup = file(&app, "power.bak")?;
    let old = fs::read_to_string(&backup).map_err(|_| "No hay nada para restaurar.")?;
    powercfg(&["/setactive", guid(&old).ok_or("Backup dañado.")?])?;
    fs::remove_file(backup).map_err(|e| e.to_string())
}
