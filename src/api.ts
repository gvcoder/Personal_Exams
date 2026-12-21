import { invoke } from "@tauri-apps/api/core";
import type {
  AppSettings,
  AttemptDetail,
  AttemptSummary,
  CreateUserRequest,
  DashboardStats,
  ExtractedDocument,
  GeneratedTestResponse,
  GenerateTestRequest,
  LeaderboardEntry,
  Question,
  SubmitAttemptRequest,
  TestDetail,
  TestSummary,
  UpdateQuestionRequest,
  UpdateUserRequest,
  User,
} from "./types";

export const api = {
  login: (username: string, password: string) =>
    invoke<User>("login", { username, password }),

  listUsers: () => invoke<User[]>("list_users"),
  createUser: (req: CreateUserRequest) => invoke<User>("create_user", { req }),
  updateUser: (req: UpdateUserRequest) => invoke<User>("update_user", { req }),
  deleteUser: (userId: string) => invoke<void>("delete_user", { userId }),

  extractDocumentText: (fileName: string, base64Data: string) =>
    invoke<ExtractedDocument>("extract_document_text", { fileName, base64Data }),

  generateTest: (req: GenerateTestRequest) =>
    invoke<GeneratedTestResponse>("generate_test", { req }),

  listTests: (publishedOnly: boolean, userId?: string) =>
    invoke<TestSummary[]>("list_tests", { publishedOnly, userId: userId ?? null }),

  getTestDetail: (testId: string) =>
    invoke<TestDetail>("get_test_detail", { testId }),

  updateTestStatus: (testId: string, status: "draft" | "published") =>
    invoke<void>("update_test_status", { testId, status }),

  deleteTest: (testId: string) => invoke<void>("delete_test", { testId }),

  updateQuestion: (req: UpdateQuestionRequest) =>
    invoke<Question>("update_question", { req }),

  deleteQuestion: (questionId: string) =>
    invoke<void>("delete_question", { questionId }),

  submitAttempt: (req: SubmitAttemptRequest) =>
    invoke<AttemptDetail>("submit_attempt", { req }),

  listAttempts: (userId?: string, testId?: string) =>
    invoke<AttemptSummary[]>("list_attempts", {
      userId: userId ?? null,
      testId: testId ?? null,
    }),

  getAttemptDetail: (attemptId: string) =>
    invoke<AttemptDetail>("get_attempt_detail", { attemptId }),

  getLeaderboard: (testId?: string) =>
    invoke<LeaderboardEntry[]>("get_leaderboard", { testId: testId ?? null }),

  getDashboardStats: () => invoke<DashboardStats>("get_dashboard_stats"),

  getSettings: () => invoke<AppSettings>("get_settings"),
  saveSettings: (settings: AppSettings) =>
    invoke<AppSettings>("save_settings", { settings }),
};

export function formatDuration(seconds: number): string {
  const m = Math.floor(seconds / 60);
  const s = Math.floor(seconds % 60);
  if (m >= 60) {
    const h = Math.floor(m / 60);
    return `${h}h ${m % 60}m`;
  }
  return `${m}m ${s.toString().padStart(2, "0")}s`;
}

export function formatDate(iso: string): string {
  try {
    return new Date(iso).toLocaleString(undefined, {
      month: "short",
      day: "numeric",
      year: "numeric",
      hour: "2-digit",
      minute: "2-digit",
    });
  } catch {
    return iso;
  }
}

export function fileToBase64(file: File): Promise<string> {
  return new Promise((resolve, reject) => {
    const reader = new FileReader();
    reader.onload = () => {
      const result = typeof reader.result === "string" ? reader.result : "";
      const comma = result.indexOf(",");
      resolve(comma >= 0 ? result.slice(comma + 1) : result);
    };
    reader.onerror = () => reject(new Error("Failed to read file."));
    reader.readAsDataURL(file);
  });
}
