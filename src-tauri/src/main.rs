#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]
mod roblox;
mod system;

fn main() {
    tauri::Builder::default()
        .manage(system::Monitor::default())
        .invoke_handler(tauri::generate_handler![
            roblox::status, roblox::play,
            system::stats, system::load_profile, system::save_profile,
            system::boost, system::restore
        ])
        .run(tauri::generate_context!())
        .expect("no se pudo iniciar Faso's Client");
}
