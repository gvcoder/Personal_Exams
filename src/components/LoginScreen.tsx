import React, { useState } from "react";
import { ShieldCheck, Sparkles, Database, Trophy, ArrowRight } from "lucide-react";
import { api } from "../api";
import type { User } from "../types";

interface Props {
  onLogin: (user: User) => void;
}

export const LoginScreen: React.FC<Props> = ({ onLogin }) => {
  const [username, setUsername] = useState("admin");
  const [password, setPassword] = useState("admin123");
  const [error, setError] = useState<string | null>(null);
  const [loading, setLoading] = useState(false);

  const handleSubmit = async (e: React.FormEvent) => {
    e.preventDefault();
    setError(null);
    setLoading(true);
    try {
      const user = await api.login(username, password);
      onLogin(user);
    } catch (err) {
      setError(String(err));
    } finally {
      setLoading(false);
    }
  };

  const quickFill = (u: string, p: string) => {
    setUsername(u);
    setPassword(p);
    setError(null);
  };

  return (
    <div className="login-shell">
      <div className="login-hero">
        <div className="brand-mark">
          <div className="brand-icon">
            <ShieldCheck size={22} color="#fff" />
          </div>
          <span>ExamForge Desktop</span>
        </div>

        <div>
          <h1>Generate, Validate &amp; Rank Certification Exams Locally.</h1>
          <p>
            A desktop-first testing studio modeled on AWS &amp; Pearson VUE exams.
            Upload TXT, DOCX, or PDF guides to generate balanced 10/30/50-question
            assessments with a strict 70% scenario / 30% definition split.
          </p>
          <div className="hero-features">
            <div className="hero-feature">
              <Sparkles size={18} color="#93c5fd" />
              <span>AI Question Generation with automated Validation &amp; Ranking scores</span>
            </div>
            <div className="hero-feature">
              <Database size={18} color="#93c5fd" />
              <span>100% Local SQLite Storage — users, question banks, and full history</span>
            </div>
            <div className="hero-feature">
              <Trophy size={18} color="#93c5fd" />
              <span>Admin Leaderboard tracking Scenario vs. Definition accuracy</span>
            </div>
          </div>
        </div>

        <div style={{ fontSize: 12, color: "rgba(226,232,240,0.65)" }}>
          Tauri v2 · SQLite · Desktop-Only (No External Hosting Required)
        </div>
      </div>

      <div className="login-panel">
        <div className="login-card">
          <h2>Sign in to ExamForge</h2>
          <p className="subtitle">Use your administrator or candidate credentials</p>

          {error && <div className="alert alert-error">{error}</div>}

          <form onSubmit={handleSubmit}>
            <div className="field">
              <label htmlFor="login-username">Username</label>
              <input
                id="login-username"
                className="input"
                value={username}
                onChange={(e) => setUsername(e.target.value)}
                placeholder="e.g. admin or alice"
                autoFocus
                required
              />
            </div>
            <div className="field">
              <label htmlFor="login-password">Password</label>
              <input
                id="login-password"
                className="input"
                type="password"
                value={password}
                onChange={(e) => setPassword(e.target.value)}
                placeholder="Enter password"
                required
              />
            </div>
            <button
              type="submit"
              className="btn btn-primary btn-lg"
              style={{ width: "100%", marginTop: 6 }}
              disabled={loading}
            >
              {loading ? <span className="spinner" /> : <ArrowRight size={17} />}
              {loading ? "Authenticating..." : "Sign In"}
            </button>
          </form>

          <div className="demo-creds">
            <div style={{ fontSize: 11.5, fontWeight: 600, color: "#64748b", textTransform: "uppercase", letterSpacing: "0.04em" }}>
              Seeded Local Accounts (Click to Fill)
            </div>
            <button type="button" className="demo-cred-btn" onClick={() => quickFill("admin", "admin123")}>
              <span><strong>admin</strong> / admin123</span>
              <span className="badge badge-blue">Admin</span>
            </button>
            <button type="button" className="demo-cred-btn" onClick={() => quickFill("alice", "pass123")}>
              <span><strong>alice</strong> / pass123</span>
              <span className="badge badge-green">Candidate</span>
            </button>
            <button type="button" className="demo-cred-btn" onClick={() => quickFill("marcus", "pass123")}>
              <span><strong>marcus</strong> / pass123</span>
              <span className="badge badge-green">Candidate</span>
            </button>
          </div>
        </div>
      </div>
    </div>
  );
};
