mod launcher;

use launcher::{
    add_project_impl, execute_toolchain_plan_impl, get_launcher_snapshot, plan_toolchain_impl,
    run_extension_command_impl, run_project_action_impl, save_settings_impl, scan_projects_impl,
    AppState, JobRecord, LauncherSettings, LauncherSnapshot, ProjectActionRequest, ToolchainPlan,
};
use tauri::State;

#[tauri::command]
fn get_launcher_state(state: State<AppState>) -> Result<LauncherSnapshot, String> {
    get_launcher_snapshot(&state).map_err(|error| error.to_string())
}

#[tauri::command]
fn save_settings(
    settings: LauncherSettings,
    state: State<AppState>,
) -> Result<LauncherSnapshot, String> {
    save_settings_impl(&state, settings).map_err(|error| error.to_string())
}

#[tauri::command]
fn add_project(path: String, state: State<AppState>) -> Result<LauncherSnapshot, String> {
    add_project_impl(&state, path).map_err(|error| error.to_string())
}

#[tauri::command]
fn scan_projects(roots: Vec<String>, state: State<AppState>) -> Result<LauncherSnapshot, String> {
    scan_projects_impl(&state, roots).map_err(|error| error.to_string())
}

#[tauri::command]
fn plan_toolchain(
    payload_id: String,
    install_path: Option<String>,
    state: State<AppState>,
) -> Result<ToolchainPlan, String> {
    plan_toolchain_impl(&state, payload_id, install_path).map_err(|error| error.to_string())
}

#[tauri::command]
fn execute_toolchain_plan(plan: ToolchainPlan) -> Result<JobRecord, String> {
    execute_toolchain_plan_impl(plan).map_err(|error| error.to_string())
}

#[tauri::command]
fn run_project_action(
    request: ProjectActionRequest,
    state: State<AppState>,
) -> Result<JobRecord, String> {
    run_project_action_impl(&state, request).map_err(|error| error.to_string())
}

#[tauri::command]
fn run_extension_command(
    extension_id: String,
    command_id: String,
    project_id: Option<String>,
    state: State<AppState>,
) -> Result<JobRecord, String> {
    run_extension_command_impl(&state, extension_id, command_id, project_id)
        .map_err(|error| error.to_string())
}

pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_dialog::init())
        .plugin(tauri_plugin_shell::init())
        .manage(AppState::load().unwrap_or_default())
        .invoke_handler(tauri::generate_handler![
            get_launcher_state,
            save_settings,
            add_project,
            scan_projects,
            plan_toolchain,
            execute_toolchain_plan,
            run_project_action,
            run_extension_command
        ])
        .run(tauri::generate_context!())
        .expect("failed to run Unreal Project Launcher");
}
