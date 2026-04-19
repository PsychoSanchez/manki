mod commands;
mod db;
pub mod dictionary;
mod models;

use db::DbState;
use tauri::Manager;

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_opener::init())
        .setup(|app| {
            let db_path = app
                .path()
                .app_data_dir()
                .expect("could not resolve app data dir")
                .join("manki.db");
            std::fs::create_dir_all(db_path.parent().unwrap()).ok();
            let (conn, instance_id) = db::init_db(db_path).expect("failed to initialize database");
            app.manage(DbState(std::sync::Mutex::new(conn)));
            app.manage(db::InstanceId(instance_id));
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            commands::lookup_word,
            commands::save_word,
            commands::get_history,
            commands::get_cards_for_review,
            commands::mark_review,
            commands::remove_from_review_and_block,
            commands::get_settings,
            commands::save_settings,
        ])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
