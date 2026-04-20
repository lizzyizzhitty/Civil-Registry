mod database;
mod commands;

use database::{init_db_internal, DbState};
use std::sync::Mutex;
use tauri::{AppHandle, Manager, State};

#[tauri::command]
fn is_setup_complete(app: AppHandle) -> bool {
    let app_dir = app.path().app_data_dir().unwrap();
    let db_path = app_dir.join("civil_registry.db");
    db_path.exists()
}

#[tauri::command]
fn setup_database(app: AppHandle, state: State<'_, DbState>, password: String) -> Result<(), String> {
    let conn = init_db_internal(&app, &password)?;
    let mut db_conn = state.conn.lock().unwrap();
    *db_conn = Some(conn);
    Ok(())
}

#[tauri::command]
fn unlock_database(app: AppHandle, state: State<'_, DbState>, password: String) -> Result<(), String> {
    let conn = init_db_internal(&app, &password)?;
    let mut db_conn = state.conn.lock().unwrap();
    *db_conn = Some(conn);
    Ok(())
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_opener::init())
        .manage(DbState {
            conn: Mutex::new(None),
        })
        .invoke_handler(tauri::generate_handler![
            is_setup_complete,
            setup_database,
            unlock_database,
            commands::get_registry_books,
            commands::create_registry_book,
            commands::delete_registry_book,
            commands::get_birth_records,
            commands::create_birth_record,
            commands::update_birth_record,
            commands::delete_birth_record,
            commands::get_birth_record,
            commands::search_records,
            commands::add_attachment,
            commands::export_backup,
            commands::restore_backup,
            commands::get_db_stats
        ])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
