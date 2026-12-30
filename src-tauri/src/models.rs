use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct User {
    pub id: String,
    pub username: String,
    pub full_name: String,
    pub email: String,
    pub role: String, // "admin" | "user"
    pub is_active: bool,
    pub must_change_password: bool,
    pub created_at: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AuthSessionResponse {
    pub token: String,
    pub user: User,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CreateUserRequest {
    pub username: String,
    pub full_name: String,
    pub email: String,
    pub role: String,
    pub password: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct UpdateUserRequest {
    pub id: String,
    pub full_name: String,
    pub email: String,
    pub role: String,
    pub is_active: bool,
    pub new_password: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Question {
    pub id: String,
    pub test_id: String,
    pub rank_order: i32,
    pub q_type: String,     // "scenario" | "definition"
    pub complexity: String, // "low" | "medium" | "high"
    pub topic: String,
    pub prompt: String,
    pub options: Vec<String>,
    pub correct_index: i32,
    pub explanation: String,
    pub quality_score: f64,
    pub validation_status: String, // "valid" | "warning" | "flagged"
    pub validation_notes: Vec<String>,
    pub source_excerpt: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct TestSummary {
    pub id: String,
    pub title: String,
    pub description: String,
    pub source_filename: String,
    pub source_type: String, // "txt" | "docx" | "pdf" | "paste"
    pub exam_style: String,  // "AWS Certification" | "Pearson VUE" | "Custom"
    pub question_count: i32,
    pub scenario_count: i32,
    pub definition_count: i32,
    pub complexity: String, // "low" | "medium" | "high" | "mixed"
    pub time_limit_minutes: i32,
    pub passing_score: f64,
    pub status: String, // "draft" | "published"
    pub avg_quality_score: f64,
    pub ai_engine_used: String,
    pub created_by: String,
    pub created_by_name: String,
    pub created_at: String,
    pub attempts_count: i32,
    pub best_user_score: Option<f64>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct TestDetail {
    pub summary: TestSummary,
    pub questions: Vec<Question>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct GenerateTestRequest {
    pub title: String,
    pub description: String,
    pub source_filename: String,
    pub source_type: String,
    pub source_text: String,
    pub exam_style: String,
    pub question_count: i32, // 10, 30, 50
    pub complexity: String,  // "low" | "medium" | "high" | "mixed"
    pub time_limit_minutes: i32,
    pub passing_score: f64,
    pub created_by: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ValidationSummary {
    pub total_questions: i32,
    pub valid_count: i32,
    pub warning_count: i32,
    pub flagged_count: i32,
    pub scenario_count: i32,
    pub definition_count: i32,
    pub scenario_percent: f64,
    pub avg_quality_score: f64,
    pub min_quality_score: f64,
    pub max_quality_score: f64,
    pub duplicate_pairs: i32,
    pub engine_used: String,
    pub fallback_reason: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct TestConnectionResult {
    pub ok: bool,
    pub provider: String,
    pub model: String,
    pub latency_ms: u64,
    pub message: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct RegenerateQuestionResponse {
    pub test: TestDetail,
    pub engine_used: String,
    pub fallback_reason: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct GeneratedTestResponse {
    pub test: TestDetail,
    pub validation: ValidationSummary,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct UpdateQuestionRequest {
    pub id: String,
    pub q_type: String,
    pub complexity: String,
    pub topic: String,
    pub prompt: String,
    pub options: Vec<String>,
    pub correct_index: i32,
    pub explanation: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SubmitAnswerInput {
    pub question_id: String,
    pub selected_index: Option<i32>,
    pub flagged: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SubmitAttemptRequest {
    pub test_id: String,
    pub user_id: String,
    pub duration_seconds: i32,
    pub answers: Vec<SubmitAnswerInput>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AttemptSummary {
    pub id: String,
    pub test_id: String,
    pub test_title: String,
    pub exam_style: String,
    pub user_id: String,
    pub username: String,
    pub user_full_name: String,
    pub total_questions: i32,
    pub correct_count: i32,
    pub score_percent: f64,
    pub passed: bool,
    pub scenario_correct: i32,
    pub scenario_total: i32,
    pub definition_correct: i32,
    pub definition_total: i32,
    pub duration_seconds: i32,
    pub submitted_at: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AttemptAnswerDetail {
    pub question: Question,
    pub selected_index: Option<i32>,
    pub is_correct: bool,
    pub flagged: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AttemptDetail {
    pub summary: AttemptSummary,
    pub answers: Vec<AttemptAnswerDetail>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct LeaderboardEntry {
    pub rank: i32,
    pub user_id: String,
    pub username: String,
    pub full_name: String,
    pub tests_taken: i32,
    pub passed_count: i32,
    pub avg_score: f64,
    pub best_score: f64,
    pub scenario_accuracy: f64,
    pub definition_accuracy: f64,
    pub avg_duration_seconds: i32,
    pub last_attempt_at: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AppSettings {
    pub ai_provider: String, // "local" | "openai" | "gemini"
    pub api_base_url: String,
    pub api_key: String,
    pub model_name: String,
    pub default_passing_score: f64,
    pub db_path: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DashboardStats {
    pub total_users: i32,
    pub total_tests: i32,
    pub published_tests: i32,
    pub total_questions: i32,
    pub total_attempts: i32,
    pub avg_pass_rate: f64,
    pub avg_score: f64,
    pub avg_question_quality: f64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ExtractedDocument {
    pub file_name: String,
    pub source_type: String,
    pub char_count: usize,
    pub word_count: usize,
    pub text: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SaveExamProgressRequest {
    pub test_id: String,
    pub current_index: i32,
    pub remaining_seconds: i32,
    pub answers_json: String,
    pub flagged_json: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct InProgressAttempt {
    pub test_id: String,
    pub test_title: String,
    pub total_questions: i32,
    pub answered_count: i32,
    pub current_index: i32,
    pub remaining_seconds: i32,
    pub answers_json: String,
    pub flagged_json: String,
    pub updated_at: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct BackupInfo {
    pub file_name: String,
    pub path: String,
    pub size_bytes: u64,
    pub created_at: String,
}
