// Learn more about Tauri commands at https://tauri.app/develop/calling-rust/
use screenshots::Screen;
use std::env;
#[tauri::command]
fn greet(name: &str) -> String {
    format!("Hello, {}! You've been greeted from Rust!", name)
}

#[tauri::command]
fn capture_screen() -> String {
    let screens = Screen::all().unwrap();

    println!("Pantallas detectadas: {}", screens.len());

    let screen = screens.iter().find(|s| s.display_info.is_primary).unwrap();

    let image = screen.capture().unwrap();

    let mut path = env::current_dir().unwrap();
    path.push("capture.png");

    image.save(&path).unwrap();

    path.to_string_lossy().to_string()
}
#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_opener::init())
        .invoke_handler(tauri::generate_handler![greet, capture_screen])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
