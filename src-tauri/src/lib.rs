// Learn more about Tauri commands at https://tauri.app/develop/calling-rust/
use screenshots::Screen;
use std::env;
use std::fs;
use tauri::Manager;
#[tauri::command]
fn greet(name: &str) -> String {
    format!("Hello, {}! You've been greeted from Rust!", name)
}

#[tauri::command]
fn capture_screen(app_handle: tauri::AppHandle) -> String {
    let screens = Screen::all().unwrap();

    println!("Pantallas detectadas: {}", screens.len());

    let screen = screens.iter().find(|s| s.display_info.is_primary).unwrap();

    let image = screen.capture().unwrap();

    //Ruta capturas
    let mut path = app_handle.path().document_dir().unwrap();
    path.push("DocumentationShot");

    fs::create_dir_all(&path).unwrap();

    let file_name = format!(
        "capture_{}.png",
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_secs()
    );
    path.push(file_name);

    image.save(&path).unwrap();

    path.to_string_lossy().to_string()
}
#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_fs::init())
        .plugin(tauri_plugin_opener::init())
        .invoke_handler(tauri::generate_handler![greet, capture_screen])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
