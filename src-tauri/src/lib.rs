mod ai_engine;
mod auth;
mod db;
mod doc_parser;
mod models;

use db::Database;
use models::*;
use std::sync::Arc;
use tauri::{Manager, State};

struct AppState {
    db: Arc<Database>,
}

#[tauri::command]
fn login(state: State<AppState>, username: String, password: String) -> Result<User, String> {
    state.db.login(&username, &password)
}

#[tauri::command]
fn list_users(state: State<AppState>) -> Result<Vec<User>, String> {
    state.db.list_users()
}

#[tauri::command]
fn create_user(state: State<AppState>, req: CreateUserRequest) -> Result<User, String> {
    state.db.create_user(req)
}

#[tauri::command]
fn update_user(state: State<AppState>, req: UpdateUserRequest) -> Result<User, String> {
    state.db.update_user(req)
}

#[tauri::command]
fn delete_user(state: State<AppState>, user_id: String) -> Result<(), String> {
    state.db.delete_user(&user_id)
}

#[tauri::command]
fn extract_document_text(file_name: String, base64_data: String) -> Result<ExtractedDocument, String> {
    doc_parser::extract_document(&file_name, &base64_data)
}

#[tauri::command]
async fn generate_test(
    state: State<'_, AppState>,
    req: GenerateTestRequest,
) -> Result<GeneratedTestResponse, String> {
    if req.title.trim().is_empty() {
        return Err("Please enter a test title.".into());
    }
    if req.source_text.trim().len() < 40 {
        return Err("Please upload a document or paste at least 40 characters of source text.".into());
    }
    let settings = state.db.get_settings()?;
    let (questions, validation) = ai_engine::generate_and_rank_questions(&req, &settings).await?;
    let test = state
        .db
        .save_generated_test(&req, &validation.engine_used, &questions)?;
    Ok(GeneratedTestResponse { test, validation })
}

#[tauri::command]
fn list_tests(
    state: State<AppState>,
    published_only: bool,
    user_id: Option<String>,
) -> Result<Vec<TestSummary>, String> {
    state.db.list_tests(published_only, user_id.as_deref())
}

#[tauri::command]
fn get_test_detail(state: State<AppState>, test_id: String) -> Result<TestDetail, String> {
    state.db.get_test_detail(&test_id)
}

#[tauri::command]
fn update_test_status(state: State<AppState>, test_id: String, status: String) -> Result<(), String> {
    state.db.update_test_status(&test_id, &status)
}

#[tauri::command]
fn delete_test(state: State<AppState>, test_id: String) -> Result<(), String> {
    state.db.delete_test(&test_id)
}

#[tauri::command]
fn update_question(state: State<AppState>, req: UpdateQuestionRequest) -> Result<Question, String> {
    state.db.update_question(req)
}

#[tauri::command]
fn delete_question(state: State<AppState>, question_id: String) -> Result<(), String> {
    state.db.delete_question(&question_id)
}

#[tauri::command]
fn submit_attempt(state: State<AppState>, req: SubmitAttemptRequest) -> Result<AttemptDetail, String> {
    state.db.submit_attempt(req)
}

#[tauri::command]
fn list_attempts(
    state: State<AppState>,
    user_id: Option<String>,
    test_id: Option<String>,
) -> Result<Vec<AttemptSummary>, String> {
    state.db.list_attempts(user_id.as_deref(), test_id.as_deref())
}

#[tauri::command]
fn get_attempt_detail(state: State<AppState>, attempt_id: String) -> Result<AttemptDetail, String> {
    state.db.get_attempt_detail(&attempt_id)
}

#[tauri::command]
fn get_leaderboard(
    state: State<AppState>,
    test_id: Option<String>,
) -> Result<Vec<LeaderboardEntry>, String> {
    state.db.get_leaderboard(test_id.as_deref())
}

#[tauri::command]
fn get_dashboard_stats(state: State<AppState>) -> Result<DashboardStats, String> {
    state.db.get_dashboard_stats()
}

#[tauri::command]
fn get_settings(state: State<AppState>) -> Result<AppSettings, String> {
    state.db.get_settings()
}

#[tauri::command]
fn save_settings(state: State<AppState>, settings: AppSettings) -> Result<AppSettings, String> {
    state.db.save_settings(&settings)
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .setup(|app| {
            let app_dir = app
                .path()
                .app_data_dir()
                .unwrap_or_else(|_| std::env::current_dir().unwrap().join(".examforge_data"));
            let db_path = app_dir.join("examforge.db");
            let db = Database::open(db_path)
                .map_err(|e| Box::<dyn std::error::Error>::from(e))?;
            app.manage(AppState { db: Arc::new(db) });
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            login,
            list_users,
            create_user,
            update_user,
            delete_user,
            extract_document_text,
            generate_test,
            list_tests,
            get_test_detail,
            update_test_status,
            delete_test,
            update_question,
            delete_question,
            submit_attempt,
            list_attempts,
            get_attempt_detail,
            get_leaderboard,
            get_dashboard_stats,
            get_settings,
            save_settings,
        ])
        .run(tauri::generate_context!())
        .expect("error while running ExamForge desktop application");
}
