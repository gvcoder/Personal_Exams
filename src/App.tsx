import React, { useState, useCallback } from "react";
import {
  LayoutDashboard,
  Sparkles,
  FileText,
  Users,
  Trophy,
  History,
  Settings,
  LogOut,
  ShieldCheck,
  CheckCircle2,
} from "lucide-react";
import { api } from "./api";
import type { AttemptDetail, TestDetail, User } from "./types";
import { LoginScreen } from "./components/LoginScreen";
import { ForcePasswordChangeModal } from "./components/ForcePasswordChangeModal";
import { AdminDashboard } from "./components/AdminDashboard";
import { TestBuilder } from "./components/TestBuilder";
import { TestCatalog } from "./components/TestCatalog";
import { UserManager } from "./components/UserManager";
import { Leaderboard } from "./components/Leaderboard";
import { SettingsView } from "./components/SettingsView";
import { ExamRunner } from "./components/ExamRunner";
import { ResultsReview } from "./components/ResultsReview";
import { HistoryView } from "./components/HistoryView";

export default function App() {
  const [user, setUser] = useState<User | null>(null);
  const [view, setView] = useState<string>("dashboard");
  const [activeExam, setActiveExam] = useState<TestDetail | null>(null);
  const [activeAttempt, setActiveAttempt] = useState<AttemptDetail | null>(null);
  const [inspectTest, setInspectTest] = useState<TestDetail | null>(null);
  const [toast, setToast] = useState<string | null>(null);

  const showToast = useCallback((msg: string) => {
    setToast(msg);
    window.setTimeout(() => setToast((cur) => (cur === msg ? null : cur)), 3400);
  }, []);

  const handleLogin = (loggedIn: User) => {
    setUser(loggedIn);
    setView(loggedIn.role === "admin" ? "dashboard" : "tests");
    setActiveExam(null);
    setActiveAttempt(null);
    setInspectTest(null);
  };

  const handleLogout = () => {
    void api.logout();
    setUser(null);
    setActiveExam(null);
    setActiveAttempt(null);
    setInspectTest(null);
  };

  const openAttemptReview = async (attemptId: string) => {
    try {
      const detail = await api.getAttemptDetail(attemptId);
      setActiveAttempt(detail);
      setActiveExam(null);
      setView("result");
    } catch (e) {
      showToast(String(e));
    }
  };

  if (!user) {
    return <LoginScreen onLogin={handleLogin} />;
  }

  if (user.mustChangePassword) {
    return (
      <ForcePasswordChangeModal
        user={user}
        onChanged={(updated) => {
          setUser(updated);
          showToast("Password updated successfully.");
        }}
        onLogout={handleLogout}
      />
    );
  }

  const isAdmin = user.role === "admin";

  const goNav = (target: string) => {
    setActiveExam(null);
    setActiveAttempt(null);
    if (target !== "builder") setInspectTest(null);
    setView(target);
  };

  return (
    <div className="app-shell">
      <aside className="sidebar">
        <div className="sidebar-brand">
          <ShieldCheck size={22} color="#60a5fa" />
          <span>ExamForge</span>
          <span className="badge-local">SQLite</span>
        </div>

        {isAdmin ? (
          <>
            <div className="nav-group-label">Administration</div>
            <button className={`nav-item ${view === "dashboard" ? "active" : ""}`} onClick={() => goNav("dashboard")}>
              <LayoutDashboard size={17} /> Dashboard
            </button>
            <button className={`nav-item ${view === "builder" ? "active" : ""}`} onClick={() => { setInspectTest(null); goNav("builder"); }}>
              <Sparkles size={17} /> Create AI Test
            </button>
            <button className={`nav-item ${view === "tests" ? "active" : ""}`} onClick={() => goNav("tests")}>
              <FileText size={17} /> Manage Exams
            </button>
            <button className={`nav-item ${view === "users" ? "active" : ""}`} onClick={() => goNav("users")}>
              <Users size={17} /> Manage Users
            </button>
            <button className={`nav-item ${view === "leaderboard" ? "active" : ""}`} onClick={() => goNav("leaderboard")}>
              <Trophy size={17} /> Leaderboard
            </button>
            <div className="nav-group-label" style={{ marginTop: 10 }}>System</div>
            <button className={`nav-item ${view === "settings" ? "active" : ""}`} onClick={() => goNav("settings")}>
              <Settings size={17} /> AI &amp; Database
            </button>
          </>
        ) : (
          <>
            <div className="nav-group-label">Candidate Portal</div>
            <button className={`nav-item ${view === "tests" ? "active" : ""}`} onClick={() => goNav("tests")}>
              <FileText size={17} /> Available Exams
            </button>
            <button className={`nav-item ${view === "history" ? "active" : ""}`} onClick={() => goNav("history")}>
              <History size={17} /> My Test History
            </button>
          </>
        )}

        <div className="sidebar-footer">
          <div className="user-chip">
            <div className="avatar">{user.fullName.slice(0, 2).toUpperCase()}</div>
            <div className="user-chip-info">
              <div className="user-chip-name">{user.fullName}</div>
              <div className="user-chip-role">{user.role}</div>
            </div>
          </div>
          <button className="nav-item" onClick={handleLogout}>
            <LogOut size={16} /> Sign Out
          </button>
        </div>
      </aside>

      <main className="main-area">
        {view === "exam" && activeExam ? (
          <ExamRunner
            test={activeExam}
            user={user}
            onComplete={(attempt) => {
              setActiveExam(null);
              setActiveAttempt(attempt);
              setView("result");
              showToast(`Exam submitted! Score: ${attempt.summary.scorePercent.toFixed(1)}%`);
            }}
            onExit={() => {
              setActiveExam(null);
              setView("tests");
            }}
          />
        ) : view === "result" && activeAttempt ? (
          <ResultsReview
            attempt={activeAttempt}
            onBack={() => {
              setActiveAttempt(null);
              setView(isAdmin ? "leaderboard" : "history");
            }}
          />
        ) : view === "dashboard" && isAdmin ? (
          <AdminDashboard onNavigate={goNav} onInspectAttempt={openAttemptReview} />
        ) : view === "builder" && isAdmin ? (
          <TestBuilder
            currentUser={user}
            initialTest={inspectTest}
            onDone={() => {
              setInspectTest(null);
              setView("tests");
            }}
            onToast={showToast}
          />
        ) : view === "users" && isAdmin ? (
          <UserManager currentUser={user} onToast={showToast} />
        ) : view === "leaderboard" && isAdmin ? (
          <Leaderboard onInspectAttempt={openAttemptReview} />
        ) : view === "settings" && isAdmin ? (
          <SettingsView onToast={showToast} />
        ) : view === "history" ? (
          <HistoryView user={user} onInspectAttempt={openAttemptReview} />
        ) : (
          <TestCatalog
            user={user}
            onStartExam={(t) => {
              setActiveExam(t);
              setView("exam");
            }}
            onInspectTest={(t) => {
              setInspectTest(t);
              setView("builder");
            }}
            onCreateNew={() => {
              setInspectTest(null);
              setView("builder");
            }}
            onToast={showToast}
          />
        )}
      </main>

      {toast && (
        <div className="toast" role="status">
          <CheckCircle2 size={16} color="#34d399" />
          <span>{toast}</span>
        </div>
      )}
    </div>
  );
}
