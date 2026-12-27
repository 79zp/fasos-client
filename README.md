# Faso's Client (MVP) - creado por Faso
## Compilar en Windows 10/11 x64
1. Instalar rustup (toolchain MSVC), Visual Studio Build Tools (C++) y WebView2 Runtime (LTSC puede no traerlo).
2. `cargo install tauri-cli --version "^2" --locked`
3. En `src-tauri`: `cargo test`, `cargo tauri dev`
4. Instalador: `cargo tauri build` (queda en `target/release/bundle/nsis`)
## Estado
Sin compilar ni probar todavía.
Falta: cerrar apps con confirmación, gráficos históricos, idiomas, backup de configuración, diagnóstico de disco/GPU, benchmarks.
Sin FastFlags a propósito: Roblox solo acepta los de su lista permitida.
La versión de Microsoft Store de Roblox no se detecta.
