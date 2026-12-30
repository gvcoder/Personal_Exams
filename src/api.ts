import { invoke } from "@tauri-apps/api/core";
import type {
  AppSettings,
  AttemptDetail,
  AttemptSummary,
  AuthSessionResponse,
  BackupInfo,
  CreateUserRequest,
  DashboardStats,
  ExtractedDocument,
  GeneratedTestResponse,
  GenerateTestRequest,
  InProgressAttempt,
  LeaderboardEntry,
  Question,
  RegenerateQuestionResponse,
  SaveExamProgressRequest,
  SubmitAttemptRequest,
  TestConnectionResult,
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

  regenerateQuestion: (questionId: string) =>
    invoke<RegenerateQuestionResponse>("regenerate_question", {
      token: requireToken(),
      questionId,
    }),

  testAiConnection: (settings: AppSettings) =>
    invoke<TestConnectionResult>("test_ai_connection", {
      token: requireToken(),
      settings,
    }),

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

  saveExamProgress: (req: SaveExamProgressRequest) =>
    invoke<InProgressAttempt>("save_exam_progress", { token: requireToken(), req }),
  getExamProgress: (testId: string) =>
    invoke<InProgressAttempt | null>("get_exam_progress", {
      token: requireToken(),
      testId,
    }),
  listInProgressAttempts: () =>
    invoke<InProgressAttempt[]>("list_in_progress_attempts", {
      token: requireToken(),
    }),
  discardExamProgress: (testId: string) =>
    invoke<void>("discard_exam_progress", { token: requireToken(), testId }),

  createDbBackup: () =>
    invoke<BackupInfo>("create_db_backup", { token: requireToken() }),
  listDbBackups: () =>
    invoke<BackupInfo[]>("list_db_backups", { token: requireToken() }),
  restoreDbBackup: (fileName: string) =>
    invoke<BackupInfo>("restore_db_backup", { token: requireToken(), fileName }),
};

export function formatBytes(bytes: number): string {
  if (bytes < 1024) return `${bytes} B`;
  if (bytes < 1024 * 1024) return `${(bytes / 1024).toFixed(1)} KB`;
  return `${(bytes / (1024 * 1024)).toFixed(2)} MB`;
}

function escapeCsvCell(value: unknown): string {
  const s = value === null || value === undefined ? "" : String(value);
  if (/[",\r\n]/.test(s)) {
    return `"${s.replace(/"/g, '""')}"`;
  }
  return s;
}

export function downloadCsv(
  fileName: string,
  headers: string[],
  rows: unknown[][]
): void {
  const lines = [
    headers.map(escapeCsvCell).join(","),
    ...rows.map((r) => r.map(escapeCsvCell).join(",")),
  ];
  const blob = new Blob([lines.join("\r\n")], { type: "text/csv;charset=utf-8;" });
  const url = URL.createObjectURL(blob);
  const a = document.createElement("a");
  a.href = url;
  a.download = fileName;
  document.body.appendChild(a);
  a.click();
  document.body.removeChild(a);
  URL.revokeObjectURL(url);
}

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
