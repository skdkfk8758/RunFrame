mod commands;
mod database;
mod error;
mod models;
mod providers;
mod services;

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_opener::init())
        .plugin(tauri_plugin_dialog::init())
        .setup(|app| {
            use tauri::Manager;
            let db_path = app
                .path()
                .app_data_dir()
                .expect("failed to get app data dir")
                .join("runframe.db");
            let database =
                database::Database::new(db_path).expect("failed to initialize database");
            app.manage(database);
            app.manage(services::process_manager::new_running_processes());
            app.manage(services::process_manager::new_pending_approvals());
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            commands::task::create_task,
            commands::task::list_tasks,
            commands::task::get_task,
            commands::task::run_task,
            commands::task::cancel_task,
            commands::step::list_steps,
            commands::step::get_step,
            commands::step::approve_step,
            commands::step::reject_step,
            commands::step::retry_step,
            commands::policy::list_policies,
            commands::policy::get_policy,
            commands::provider::list_providers,
            commands::provider::get_provider_status,
            commands::project::open_project,
            commands::project::list_recent_projects,
        ])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
