mod ai_engine;
mod auth;
mod db;
mod doc_parser;
mod models;
mod secrets;

use auth::SessionStore;
use db::Database;
use models::*;
use std::sync::Arc;
use tauri::{Manager, State};

struct AppState {
    db: Arc<Database>,
    sessions: Arc<SessionStore>,
}

#[tauri::command]
fn login(
    state: State<AppState>,
    username: String,
    password: String,
) -> Result<AuthSessionResponse, String> {
    let user = state.db.login(&username, &password)?;
    let token = state.sessions.create_session(&user);
    Ok(AuthSessionResponse { token, user })
}

#[tauri::command]
fn logout(state: State<AppState>, token: String) -> Result<(), String> {
    state.sessions.revoke_session(&token);
    Ok(())
}

#[tauri::command]
fn change_own_password(
    state: State<AppState>,
    token: String,
    current_password: String,
    new_password: String,
) -> Result<User, String> {
    let session = state.sessions.get_session(&token)?;
    let user = state
        .db
        .change_own_password(&session.user_id, &current_password, &new_password)?;
    state.sessions.clear_must_change_password(&session.user_id);
    Ok(user)
}

#[tauri::command]
fn list_users(state: State<AppState>, token: String) -> Result<Vec<User>, String> {
    state.sessions.require_admin(&token)?;
    state.db.list_users()
}

#[tauri::command]
fn create_user(
    state: State<AppState>,
    token: String,
    req: CreateUserRequest,
) -> Result<User, String> {
    state.sessions.require_admin(&token)?;
    state.db.create_user(req)
}

#[tauri::command]
fn update_user(
    state: State<AppState>,
    token: String,
    req: UpdateUserRequest,
) -> Result<User, String> {
    state.sessions.require_admin(&token)?;
    let target_id = req.id.clone();
    let updated = state.db.update_user(req)?;
    if !updated.is_active {
        state.sessions.revoke_user_sessions(&target_id);
    }
    Ok(updated)
}

#[tauri::command]
fn delete_user(
    state: State<AppState>,
    token: String,
    user_id: String,
) -> Result<(), String> {
    let session = state.sessions.require_admin(&token)?;
    if session.user_id == user_id {
        return Err("You cannot delete your own active administrator account.".into());
    }
    state.db.delete_user(&user_id)?;
    state.sessions.revoke_user_sessions(&user_id);
    Ok(())
}

#[tauri::command]
fn extract_document_text(
    state: State<AppState>,
    token: String,
    file_name: String,
    base64_data: String,
) -> Result<ExtractedDocument, String> {
    state.sessions.require_admin(&token)?;
    doc_parser::extract_document(&file_name, &base64_data)
}

#[tauri::command]
async fn generate_test(
    state: State<'_, AppState>,
    token: String,
    mut req: GenerateTestRequest,
) -> Result<GeneratedTestResponse, String> {
    let session = state.sessions.require_admin(&token)?;
    req.created_by = session.user_id;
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
    token: String,
    published_only: bool,
    user_id: Option<String>,
) -> Result<Vec<TestSummary>, String> {
    let session = state.sessions.get_active_session(&token)?;
    let (effective_published_only, effective_user_id) = if session.is_admin() {
        (published_only, user_id)
    } else {
        (true, Some(session.user_id))
    };
    state
        .db
        .list_tests(effective_published_only, effective_user_id.as_deref())
}

#[tauri::command]
fn get_test_detail(
    state: State<AppState>,
    token: String,
    test_id: String,
) -> Result<TestDetail, String> {
    let session = state.sessions.get_active_session(&token)?;
    let detail = state.db.get_test_detail(&test_id)?;
    if !session.is_admin() && detail.summary.status != "published" {
        return Err("Forbidden: this exam is not published.".into());
    }
    Ok(detail)
}

#[tauri::command]
fn update_test_status(
    state: State<AppState>,
    token: String,
    test_id: String,
    status: String,
) -> Result<(), String> {
    state.sessions.require_admin(&token)?;
    state.db.update_test_status(&test_id, &status)
}

#[tauri::command]
fn delete_test(
    state: State<AppState>,
    token: String,
    test_id: String,
) -> Result<(), String> {
    state.sessions.require_admin(&token)?;
    state.db.delete_test(&test_id)
}

#[tauri::command]
fn update_question(
    state: State<AppState>,
    token: String,
    req: UpdateQuestionRequest,
) -> Result<Question, String> {
    state.sessions.require_admin(&token)?;
    state.db.update_question(req)
}

#[tauri::command]
fn delete_question(
    state: State<AppState>,
    token: String,
    question_id: String,
) -> Result<(), String> {
    state.sessions.require_admin(&token)?;
    state.db.delete_question(&question_id)
}

#[tauri::command]
async fn regenerate_question(
    state: State<'_, AppState>,
    token: String,
    question_id: String,
) -> Result<RegenerateQuestionResponse, String> {
    state.sessions.require_admin(&token)?;
    let (test_id, source_text, source_filename, exam_style, prev_q) =
        state.db.get_question_regen_context(&question_id)?;
    let settings = state.db.get_settings()?;
    let (replacement, engine_used, fallback_reason) =
        ai_engine::regenerate_single_question(&source_text, &source_filename, &exam_style, &prev_q, &settings).await;
    let test = state.db.replace_question_and_rerank(
        &test_id,
        &question_id,
        &replacement,
        &source_text,
        &engine_used,
    )?;
    Ok(RegenerateQuestionResponse {
        test,
        engine_used,
        fallback_reason,
    })
}

#[tauri::command]
async fn test_ai_connection(
    state: State<'_, AppState>,
    token: String,
    settings: AppSettings,
) -> Result<TestConnectionResult, String> {
    state.sessions.require_admin(&token)?;
    Ok(ai_engine::test_connection(&settings).await)
}

#[tauri::command]
fn submit_attempt(
    state: State<AppState>,
    token: String,
    mut req: SubmitAttemptRequest,
) -> Result<AttemptDetail, String> {
    let session = state.sessions.get_active_session(&token)?;
    if !session.is_admin() {
        let test = state.db.get_test_detail(&req.test_id)?;
        if test.summary.status != "published" {
            return Err("Forbidden: cannot submit an attempt for an unpublished exam.".into());
        }
        req.user_id = session.user_id;
    }
    state.db.submit_attempt(req)
}

#[tauri::command]
fn list_attempts(
    state: State<AppState>,
    token: String,
    user_id: Option<String>,
    test_id: Option<String>,
) -> Result<Vec<AttemptSummary>, String> {
    let session = state.sessions.get_active_session(&token)?;
    let effective_user_id = if session.is_admin() {
        user_id
    } else {
        Some(session.user_id)
    };
    state
        .db
        .list_attempts(effective_user_id.as_deref(), test_id.as_deref())
}

#[tauri::command]
fn get_attempt_detail(
    state: State<AppState>,
    token: String,
    attempt_id: String,
) -> Result<AttemptDetail, String> {
    let _session = state.sessions.get_active_session(&token)?;
    let detail = state.db.get_attempt_detail(&attempt_id)?;
    state
        .sessions
        .require_self_or_admin(&token, &detail.summary.user_id)?;
    Ok(detail)
}

#[tauri::command]
fn get_leaderboard(
    state: State<AppState>,
    token: String,
    test_id: Option<String>,
) -> Result<Vec<LeaderboardEntry>, String> {
    state.sessions.require_admin(&token)?;
    state.db.get_leaderboard(test_id.as_deref())
}

#[tauri::command]
fn get_dashboard_stats(
    state: State<AppState>,
    token: String,
) -> Result<DashboardStats, String> {
    state.sessions.require_admin(&token)?;
    state.db.get_dashboard_stats()
}

#[tauri::command]
fn get_settings(state: State<AppState>, token: String) -> Result<AppSettings, String> {
    state.sessions.require_admin(&token)?;
    state.db.get_settings()
}

#[tauri::command]
fn save_settings(
    state: State<AppState>,
    token: String,
    settings: AppSettings,
) -> Result<AppSettings, String> {
    state.sessions.require_admin(&token)?;
    state.db.save_settings(&settings)
}

#[tauri::command]
fn save_exam_progress(
    state: State<AppState>,
    token: String,
    req: SaveExamProgressRequest,
) -> Result<InProgressAttempt, String> {
    let session = state.sessions.get_active_session(&token)?;
    state.db.save_exam_progress(&session.user_id, &req)
}

#[tauri::command]
fn get_exam_progress(
    state: State<AppState>,
    token: String,
    test_id: String,
) -> Result<Option<InProgressAttempt>, String> {
    let session = state.sessions.get_active_session(&token)?;
    state.db.get_exam_progress(&session.user_id, &test_id)
}

#[tauri::command]
fn list_in_progress_attempts(
    state: State<AppState>,
    token: String,
) -> Result<Vec<InProgressAttempt>, String> {
    let session = state.sessions.get_active_session(&token)?;
    state.db.list_in_progress_attempts(&session.user_id)
}

#[tauri::command]
fn discard_exam_progress(
    state: State<AppState>,
    token: String,
    test_id: String,
) -> Result<(), String> {
    let session = state.sessions.get_active_session(&token)?;
    state.db.discard_exam_progress(&session.user_id, &test_id)
}

#[tauri::command]
fn create_db_backup(state: State<AppState>, token: String) -> Result<BackupInfo, String> {
    state.sessions.require_admin(&token)?;
    state.db.create_db_backup("examforge_backup")
}

#[tauri::command]
fn list_db_backups(state: State<AppState>, token: String) -> Result<Vec<BackupInfo>, String> {
    state.sessions.require_admin(&token)?;
    state.db.list_db_backups()
}

#[tauri::command]
fn restore_db_backup(
    state: State<AppState>,
    token: String,
    file_name: String,
) -> Result<BackupInfo, String> {
    state.sessions.require_admin(&token)?;
    let safety = state.db.restore_db_backup(&file_name)?;
    // Force clean re-authentication after replacing the database
    Ok(safety)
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
            app.manage(AppState {
                db: Arc::new(db),
                sessions: Arc::new(SessionStore::new()),
            });
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            login,
            logout,
            change_own_password,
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
            regenerate_question,
            test_ai_connection,
            submit_attempt,
            list_attempts,
            get_attempt_detail,
            get_leaderboard,
            get_dashboard_stats,
            get_settings,
            save_settings,
            save_exam_progress,
            get_exam_progress,
            list_in_progress_attempts,
            discard_exam_progress,
            create_db_backup,
            list_db_backups,
            restore_db_backup,
        ])
        .run(tauri::generate_context!())
        .expect("error while running ExamForge desktop application");
}
