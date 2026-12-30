export type UserRole = "admin" | "user";

export interface User {
  id: string;
  username: string;
  fullName: string;
  email: string;
  role: UserRole;
  isActive: boolean;
  mustChangePassword: boolean;
  createdAt: string;
}

export interface AuthSessionResponse {
  token: string;
  user: User;
}

export interface CreateUserRequest {
  username: string;
  fullName: string;
  email: string;
  role: UserRole;
  password: string;
}

export interface UpdateUserRequest {
  id: string;
  fullName: string;
  email: string;
  role: UserRole;
  isActive: boolean;
  newPassword?: string | null;
}

export type QuestionType = "scenario" | "definition";
export type ComplexityLevel = "low" | "medium" | "high";
export type TestComplexity = "low" | "medium" | "high" | "mixed";
export type ValidationStatus = "valid" | "warning" | "flagged";

export interface Question {
  id: string;
  testId: string;
  rankOrder: number;
  qType: QuestionType;
  complexity: ComplexityLevel;
  topic: string;
  prompt: string;
  options: string[];
  correctIndex: number;
  explanation: string;
  qualityScore: number;
  validationStatus: ValidationStatus;
  validationNotes: string[];
  sourceExcerpt: string;
}

export interface TestSummary {
  id: string;
  title: string;
  description: string;
  sourceFilename: string;
  sourceType: string;
  examStyle: string;
  questionCount: number;
  scenarioCount: number;
  definitionCount: number;
  complexity: TestComplexity;
  timeLimitMinutes: number;
  passingScore: number;
  status: "draft" | "published";
  avgQualityScore: number;
  aiEngineUsed: string;
  createdBy: string;
  createdByName: string;
  createdAt: string;
  attemptsCount: number;
  bestUserScore: number | null;
}

export interface TestDetail {
  summary: TestSummary;
  questions: Question[];
}

export interface GenerateTestRequest {
  title: string;
  description: string;
  sourceFilename: string;
  sourceType: string;
  sourceText: string;
  examStyle: string;
  questionCount: number;
  complexity: TestComplexity;
  timeLimitMinutes: number;
  passingScore: number;
  createdBy: string;
}

export interface ValidationSummary {
  totalQuestions: number;
  validCount: number;
  warningCount: number;
  flaggedCount: number;
  scenarioCount: number;
  definitionCount: number;
  scenarioPercent: number;
  avgQualityScore: number;
  minQualityScore: number;
  maxQualityScore: number;
  duplicatePairs: number;
  engineUsed: string;
  fallbackReason?: string | null;
}

export interface TestConnectionResult {
  ok: boolean;
  provider: string;
  model: string;
  latencyMs: number;
  message: string;
}

export interface RegenerateQuestionResponse {
  test: TestDetail;
  engineUsed: string;
  fallbackReason?: string | null;
}

export interface GeneratedTestResponse {
  test: TestDetail;
  validation: ValidationSummary;
}

export interface UpdateQuestionRequest {
  id: string;
  qType: QuestionType;
  complexity: ComplexityLevel;
  topic: string;
  prompt: string;
  options: string[];
  correctIndex: number;
  explanation: string;
}

export interface SubmitAnswerInput {
  questionId: string;
  selectedIndex: number | null;
  flagged: boolean;
}

export interface SubmitAttemptRequest {
  testId: string;
  userId: string;
  durationSeconds: number;
  answers: SubmitAnswerInput[];
}

export interface AttemptSummary {
  id: string;
  testId: string;
  testTitle: string;
  examStyle: string;
  userId: string;
  username: string;
  userFullName: string;
  totalQuestions: number;
  correctCount: number;
  scorePercent: number;
  passed: boolean;
  scenarioCorrect: number;
  scenarioTotal: number;
  definitionCorrect: number;
  definitionTotal: number;
  durationSeconds: number;
  submittedAt: string;
}

export interface AttemptAnswerDetail {
  question: Question;
  selectedIndex: number | null;
  isCorrect: boolean;
  flagged: boolean;
}

export interface AttemptDetail {
  summary: AttemptSummary;
  answers: AttemptAnswerDetail[];
}

export interface LeaderboardEntry {
  rank: number;
  userId: string;
  username: string;
  fullName: string;
  testsTaken: number;
  passedCount: number;
  avgScore: number;
  bestScore: number;
  scenarioAccuracy: number;
  definitionAccuracy: number;
  avgDurationSeconds: number;
  lastAttemptAt: string;
}

export interface AppSettings {
  aiProvider: "local" | "openai" | "gemini";
  apiBaseUrl: string;
  apiKey: string;
  modelName: string;
  defaultPassingScore: number;
  dbPath: string;
}

export interface DashboardStats {
  totalUsers: number;
  totalTests: number;
  publishedTests: number;
  totalQuestions: number;
  totalAttempts: number;
  avgPassRate: number;
  avgScore: number;
  avgQuestionQuality: number;
}

export interface ExtractedDocument {
  fileName: string;
  sourceType: string;
  charCount: number;
  wordCount: number;
  text: string;
}

export interface SaveExamProgressRequest {
  testId: string;
  currentIndex: number;
  remainingSeconds: number;
  answersJson: string;
  flaggedJson: string;
}

export interface InProgressAttempt {
  testId: string;
  testTitle: string;
  totalQuestions: number;
  answeredCount: number;
  currentIndex: number;
  remainingSeconds: number;
  answersJson: string;
  flaggedJson: string;
  updatedAt: string;
}

export interface BackupInfo {
  fileName: string;
  path: string;
  sizeBytes: number;
  createdAt: string;
}
