import React, { useEffect, useState } from "react";
import { Users, FileText, CheckCircle2, Sparkles, Plus, Trophy, ArrowRight } from "lucide-react";
import { api, formatDate } from "../api";
import type { AttemptSummary, DashboardStats } from "../types";

interface Props {
  onNavigate: (view: string) => void;
  onInspectAttempt: (attemptId: string) => void;
}

export const AdminDashboard: React.FC<Props> = ({ onNavigate, onInspectAttempt }) => {
  const [stats, setStats] = useState<DashboardStats | null>(null);
  const [recent, setRecent] = useState<AttemptSummary[]>([]);
  const [loading, setLoading] = useState(true);

  useEffect(() => {
    let active = true;
    Promise.all([api.getDashboardStats(), api.listAttempts()])
      .then(([s, a]) => {
        if (!active) return;
        setStats(s);
        setRecent(a.slice(0, 6));
      })
      .finally(() => active && setLoading(false));
    return () => {
      active = false;
    };
  }, []);

  if (loading || !stats) {
    return <div className="empty-state">Loading dashboard metrics...</div>;
  }

  return (
    <div>
      <div className="page-header">
        <div>
          <h1>Admin Dashboard</h1>
          <p>Overview of users, AI-generated exams, validation quality, and candidate performance.</p>
        </div>
        <div className="flex-row">
          <button className="btn btn-secondary" onClick={() => onNavigate("leaderboard")}>
            <Trophy size={16} />
            Leaderboard
          </button>
          <button className="btn btn-primary" onClick={() => onNavigate("builder")}>
            <Plus size={16} />
            Create AI Test
          </button>
        </div>
      </div>

      <div className="kpi-grid">
        <div className="kpi-card">
          <div className="kpi-label">
            <span>Registered Users</span>
            <Users size={16} color="#2563eb" />
          </div>
          <div className="kpi-value">{stats.totalUsers}</div>
          <div className="kpi-sub">Stored in local SQLite</div>
        </div>
        <div className="kpi-card">
          <div className="kpi-label">
            <span>Tests &amp; Question Bank</span>
            <FileText size={16} color="#7c3aed" />
          </div>
          <div className="kpi-value">{stats.totalTests}</div>
          <div className="kpi-sub">
            {stats.publishedTests} published · {stats.totalQuestions} questions
          </div>
        </div>
        <div className="kpi-card">
          <div className="kpi-label">
            <span>Avg Question Quality</span>
            <Sparkles size={16} color="#d97706" />
          </div>
          <div className="kpi-value">{stats.avgQuestionQuality.toFixed(1)}%</div>
          <div className="kpi-sub">Validated &amp; ranked score</div>
        </div>
        <div className="kpi-card">
          <div className="kpi-label">
            <span>Candidate Pass Rate</span>
            <CheckCircle2 size={16} color="#059669" />
          </div>
          <div className="kpi-value">{stats.avgPassRate.toFixed(0)}%</div>
          <div className="kpi-sub">
            {stats.totalAttempts} attempts · {stats.avgScore.toFixed(1)}% avg score
          </div>
        </div>
      </div>

      <div className="grid-2" style={{ marginBottom: 20 }}>
        <div className="card">
          <div className="card-header">
            <h3 className="card-title">Quick Actions</h3>
          </div>
          <div style={{ display: "grid", gap: 10 }}>
            <button
              className="demo-cred-btn"
              style={{ padding: "12px 14px" }}
              onClick={() => onNavigate("builder")}
            >
              <div>
                <div style={{ fontWeight: 600, fontSize: 13.5 }}>Upload TXT / DOCX / PDF &amp; Generate Exam</div>
                <div className="muted" style={{ fontSize: 12 }}>Choose 10, 30, or 50 questions · 70% scenario / 30% definition</div>
              </div>
              <ArrowRight size={16} color="#2563eb" />
            </button>
            <button
              className="demo-cred-btn"
              style={{ padding: "12px 14px" }}
              onClick={() => onNavigate("users")}
            >
              <div>
                <div style={{ fontWeight: 600, fontSize: 13.5 }}>Create &amp; Manage Users</div>
                <div className="muted" style={{ fontSize: 12 }}>Add candidates, reset passwords, or assign admin roles</div>
              </div>
              <ArrowRight size={16} color="#2563eb" />
            </button>
            <button
              className="demo-cred-btn"
              style={{ padding: "12px 14px" }}
              onClick={() => onNavigate("settings")}
            >
              <div>
                <div style={{ fontWeight: 600, fontSize: 13.5 }}>Configure AI Provider</div>
                <div className="muted" style={{ fontSize: 12 }}>Use built-in Offline Synthesizer, OpenAI/Ollama, or Gemini</div>
              </div>
              <ArrowRight size={16} color="#2563eb" />
            </button>
          </div>
        </div>

        <div className="card">
          <div className="card-header">
            <h3 className="card-title">Blueprint Standard</h3>
            <span className="badge badge-blue">Enforced</span>
          </div>
          <p className="muted" style={{ marginTop: 0, fontSize: 13 }}>
            Every generated exam automatically enforces the AWS/Pearson-inspired question distribution and runs quality ranking before publishing.
          </p>
          <div className="ratio-bar">
            <div className="ratio-scenario" style={{ width: "70%" }} />
            <div className="ratio-definition" style={{ width: "30%" }} />
          </div>
          <div className="flex-between" style={{ fontSize: 12.5, marginBottom: 14 }}>
            <span><strong style={{ color: "var(--primary)" }}>70%</strong> Scenario-Based</span>
            <span><strong style={{ color: "var(--purple)" }}>30%</strong> Definitions &amp; Abbreviations</span>
          </div>
          <div className="form-row-3">
            <div style={{ padding: 10, borderRadius: 8, background: "var(--surface-alt)", border: "1px solid var(--border)" }}>
              <div style={{ fontWeight: 700, fontSize: 15 }}>10 Qs</div>
              <div className="muted" style={{ fontSize: 11.5 }}>7 Scen · 3 Def</div>
            </div>
            <div style={{ padding: 10, borderRadius: 8, background: "var(--surface-alt)", border: "1px solid var(--border)" }}>
              <div style={{ fontWeight: 700, fontSize: 15 }}>30 Qs</div>
              <div className="muted" style={{ fontSize: 11.5 }}>21 Scen · 9 Def</div>
            </div>
            <div style={{ padding: 10, borderRadius: 8, background: "var(--surface-alt)", border: "1px solid var(--border)" }}>
              <div style={{ fontWeight: 700, fontSize: 15 }}>50 Qs</div>
              <div className="muted" style={{ fontSize: 11.5 }}>35 Scen · 15 Def</div>
            </div>
          </div>
        </div>
      </div>

      <div className="card">
        <div className="card-header">
          <h3 className="card-title">Recent Test Attempts</h3>
          <button className="btn btn-ghost btn-sm" onClick={() => onNavigate("leaderboard")}>
            View Full Leaderboard
          </button>
        </div>
        {recent.length === 0 ? (
          <div className="empty-state">No attempts recorded yet.</div>
        ) : (
          <div className="table-wrap">
            <table>
              <thead>
                <tr>
                  <th>Candidate</th>
                  <th>Test</th>
                  <th>Score</th>
                  <th>Scenario / Def</th>
                  <th>Status</th>
                  <th>Submitted</th>
                  <th />
                </tr>
              </thead>
              <tbody>
                {recent.map((a) => (
                  <tr key={a.id}>
                    <td>
                      <strong>{a.userFullName}</strong>
                      <div className="muted" style={{ fontSize: 11.5 }}>@{a.username}</div>
                    </td>
                    <td>{a.testTitle}</td>
                    <td><strong>{a.scorePercent.toFixed(0)}%</strong> ({a.correctCount}/{a.totalQuestions})</td>
                    <td>
                      <span className="muted">{a.scenarioCorrect}/{a.scenarioTotal} · {a.definitionCorrect}/{a.definitionTotal}</span>
                    </td>
                    <td>
                      <span className={`badge ${a.passed ? "badge-green" : "badge-red"}`}>
                        {a.passed ? "PASS" : "FAIL"}
                      </span>
                    </td>
                    <td className="muted">{formatDate(a.submittedAt)}</td>
                    <td style={{ textAlign: "right" }}>
                      <button className="btn btn-secondary btn-sm" onClick={() => onInspectAttempt(a.id)}>
                        Review
                      </button>
                    </td>
                  </tr>
                ))}
              </tbody>
            </table>
          </div>
        )}
      </div>
    </div>
  );
};
