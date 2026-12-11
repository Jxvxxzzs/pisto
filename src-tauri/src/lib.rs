mod commands;
mod db;
mod error;
mod models;

use std::path::PathBuf;
use std::sync::Mutex;
use tauri::Manager;

pub struct Db {
    pub conn: Mutex<rusqlite::Connection>,
    pub path: PathBuf,
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_opener::init())
        .plugin(tauri_plugin_dialog::init())
        .setup(|app| {
            let dir = app
                .path()
                .app_data_dir()
                .map_err(|e| std::io::Error::other(e.to_string()))?;
            let path = dir.join("pisto.db");
            let conn = db::open(&path).map_err(|e| std::io::Error::other(e.to_string()))?;
            app.manage(Db {
                conn: Mutex::new(conn),
                path,
            });
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            commands::bootstrap,
            commands::dashboard,
            commands::report,
            commands::list_transactions,
            commands::create_transaction,
            commands::update_transaction,
            commands::delete_transaction,
            commands::list_accounts,
            commands::create_account,
            commands::update_account,
            commands::delete_account,
            commands::list_categories,
            commands::create_category,
            commands::delete_category,
            commands::list_budgets,
            commands::set_budget,
            commands::copy_budgets,
            commands::list_goals,
            commands::create_goal,
            commands::contribute_goal,
            commands::delete_goal,
            commands::list_rates,
            commands::set_rate,
            commands::get_settings,
            commands::set_setting,
            commands::export_csv,
            commands::backup_save,
            commands::backup_load,
            commands::db_path,
        ])
        .run(tauri::generate_context!())
        .expect("error al ejecutar Pisto");
}
