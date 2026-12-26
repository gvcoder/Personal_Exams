import { invoke } from "@tauri-apps/api/core";
import type {
  AppSettings,
  AttemptDetail,
  AttemptSummary,
  AuthSessionResponse,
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

let sessionToken: string | null = null;

function requireToken(): string {
  return sessionToken ?? "";
}

export const api = {
  login: async (username: string, password: string): Promise<User> => {
    const res = await invoke<AuthSessionResponse>("login", { username, password });
    sessionToken = res.token;
    return res.user;
  },

  logout: async (): Promise<void> => {
    const tok = sessionToken;
    sessionToken = null;
    if (tok) {
      await invoke<void>("logout", { token: tok }).catch(() => {});
    }
  },

  changeOwnPassword: (currentPassword: string, newPassword: string) =>
    invoke<User>("change_own_password", {
      token: requireToken(),
      currentPassword,
      newPassword,
    }),

  listUsers: () => invoke<User[]>("list_users", { token: requireToken() }),
  createUser: (req: CreateUserRequest) =>
    invoke<User>("create_user", { token: requireToken(), req }),
  updateUser: (req: UpdateUserRequest) =>
    invoke<User>("update_user", { token: requireToken(), req }),
  deleteUser: (userId: string) =>
    invoke<void>("delete_user", { token: requireToken(), userId }),

  extractDocumentText: (fileName: string, base64Data: string) =>
    invoke<ExtractedDocument>("extract_document_text", {
      token: requireToken(),
      fileName,
      base64Data,
    }),

  generateTest: (req: GenerateTestRequest) =>
    invoke<GeneratedTestResponse>("generate_test", { token: requireToken(), req }),

  listTests: (publishedOnly: boolean, userId?: string) =>
    invoke<TestSummary[]>("list_tests", {
      token: requireToken(),
      publishedOnly,
      userId: userId ?? null,
    }),

  getTestDetail: (testId: string) =>
    invoke<TestDetail>("get_test_detail", { token: requireToken(), testId }),

  updateTestStatus: (testId: string, status: "draft" | "published") =>
    invoke<void>("update_test_status", { token: requireToken(), testId, status }),

  deleteTest: (testId: string) =>
    invoke<void>("delete_test", { token: requireToken(), testId }),

  updateQuestion: (req: UpdateQuestionRequest) =>
    invoke<Question>("update_question", { token: requireToken(), req }),

  deleteQuestion: (questionId: string) =>
    invoke<void>("delete_question", { token: requireToken(), questionId }),

  submitAttempt: (req: SubmitAttemptRequest) =>
    invoke<AttemptDetail>("submit_attempt", { token: requireToken(), req }),

  listAttempts: (userId?: string, testId?: string) =>
    invoke<AttemptSummary[]>("list_attempts", {
      token: requireToken(),
      userId: userId ?? null,
      testId: testId ?? null,
    }),

  getAttemptDetail: (attemptId: string) =>
    invoke<AttemptDetail>("get_attempt_detail", {
      token: requireToken(),
      attemptId,
    }),

  getLeaderboard: (testId?: string) =>
    invoke<LeaderboardEntry[]>("get_leaderboard", {
      token: requireToken(),
      testId: testId ?? null,
    }),

  getDashboardStats: () =>
    invoke<DashboardStats>("get_dashboard_stats", { token: requireToken() }),

  getSettings: () =>
    invoke<AppSettings>("get_settings", { token: requireToken() }),
  saveSettings: (settings: AppSettings) =>
    invoke<AppSettings>("save_settings", { token: requireToken(), settings }),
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
