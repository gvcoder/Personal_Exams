import React, { useEffect, useState } from "react";
import { Play, Plus, Eye, Globe, Trash2, Clock, Award, Sparkles, Search } from "lucide-react";
import { api, formatDate, formatDuration } from "../api";
import type { InProgressAttempt, TestDetail, TestSummary, User } from "../types";
import { Modal } from "./ConfirmDialog";

interface Props {
  user: User;
  onStartExam: (test: TestDetail) => void;
  onInspectTest: (test: TestDetail) => void;
  onCreateNew: () => void;
  onToast: (msg: string) => void;
}

export const TestCatalog: React.FC<Props> = ({
  user,
  onStartExam,
  onInspectTest,
  onCreateNew,
  onToast,
}) => {
  const isAdmin = user.role === "admin";
  const [tests, setTests] = useState<TestSummary[]>([]);
  const [inProgress, setInProgress] = useState<Record<string, InProgressAttempt>>({});
  const [deleteTarget, setDeleteTarget] = useState<TestSummary | null>(null);
  const [searchQuery, setSearchQuery] = useState("");
  const [complexityFilter, setComplexityFilter] = useState<string>("all");
  const [statusFilter, setStatusFilter] = useState<string>("all");
  const [loading, setLoading] = useState(true);
  const [error, setError] = useState<string | null>(null);

  const load = async () => {
    setLoading(true);
    try {
      const [list, savedList] = await Promise.all([
        api.listTests(!isAdmin, isAdmin ? undefined : user.id),
        api.listInProgressAttempts().catch(() => [] as InProgressAttempt[]),
      ]);
      setTests(list);
      const map: Record<string, InProgressAttempt> = {};
      for (const s of savedList) map[s.testId] = s;
      setInProgress(map);
    } catch (e) {
      setError(String(e));
    } finally {
      setLoading(false);
    }
  };

  const handleDiscardProgress = async (testId: string) => {
    try {
      await api.discardExamProgress(testId);
      try {
        window.localStorage.removeItem(`examforge_shuffle_${user.id}_${testId}`);
      } catch {
        // ignore
      }
      setInProgress((prev) => {
        const next = { ...prev };
        delete next[testId];
        return next;
      });
      onToast("Saved exam progress discarded.");
    } catch (e) {
      setError(String(e));
    }
  };

  useEffect(() => {
    load();
  }, [isAdmin, user.id]);

  const handleOpenInspect = async (id: string) => {
    try {
      const detail = await api.getTestDetail(id);
      onInspectTest(detail);
    } catch (e) {
      setError(String(e));
    }
  };

  const handleStart = async (id: string) => {
    try {
      const detail = await api.getTestDetail(id);
      if (detail.questions.length === 0) {
        setError("This test has no questions yet.");
        return;
      }
      onStartExam(detail);
    } catch (e) {
      setError(String(e));
    }
  };

  const handleTogglePublish = async (t: TestSummary) => {
    const next = t.status === "published" ? "draft" : "published";
    try {
      await api.updateTestStatus(t.id, next);
      onToast(next === "published" ? `"${t.title}" published.` : `"${t.title}" moved to draft.`);
      await load();
    } catch (e) {
      setError(String(e));
    }
  };

  const confirmDelete = async () => {
    if (!deleteTarget) return;
    try {
      await api.deleteTest(deleteTarget.id);
      onToast(`Deleted "${deleteTarget.title}".`);
      setDeleteTarget(null);
      await load();
    } catch (e) {
      setError(String(e));
      setDeleteTarget(null);
    }
  };

  const filteredTests = tests.filter((t) => {
    const q = searchQuery.trim().toLowerCase();
    const matchesSearch =
      !q ||
      t.title.toLowerCase().includes(q) ||
      t.examStyle.toLowerCase().includes(q) ||
      t.sourceFilename.toLowerCase().includes(q);
    const matchesComplexity = complexityFilter === "all" || t.complexity === complexityFilter;
    const matchesStatus = !isAdmin || statusFilter === "all" || t.status === statusFilter;
    return matchesSearch && matchesComplexity && matchesStatus;
  });

  return (
    <div>
      <div className="page-header">
        <div>
          <h1>{isAdmin ? "Manage Exams" : "Available Exams"}</h1>
          <p>
            {isAdmin
              ? "Review AI-generated exams, inspect validation rankings, and publish tests for candidates."
              : "Choose a published certification exam. Results are automatically saved for review."}
          </p>
        </div>
        {isAdmin && (
          <button className="btn btn-primary" onClick={onCreateNew}>
            <Plus size={16} /> Create AI Test
          </button>
        )}
      </div>

      {error && <div className="alert alert-error">{error}</div>}

      {tests.length > 0 && (
        <div className="flex-between" style={{ marginBottom: 14, flexWrap: "wrap", gap: 10 }}>
          <div style={{ position: "relative", minWidth: 240, flex: "1 1 240px", maxWidth: 360 }}>
            <Search size={14} style={{ position: "absolute", left: 10, top: "50%", transform: "translateY(-50%)", color: "var(--text-muted)" }} />
            <input
              className="input"
              style={{ paddingLeft: 32 }}
              value={searchQuery}
              onChange={(e) => setSearchQuery(e.target.value)}
              placeholder="Search exam title, style, or file..."
            />
          </div>
          <div className="flex-row">
            <select className="select" style={{ width: 150 }} value={complexityFilter} onChange={(e) => setComplexityFilter(e.target.value)}>
              <option value="all">All Complexity</option>
              <option value="low">Low</option>
              <option value="medium">Medium</option>
              <option value="high">High</option>
              <option value="mixed">Mixed</option>
            </select>
            {isAdmin && (
              <select className="select" style={{ width: 140 }} value={statusFilter} onChange={(e) => setStatusFilter(e.target.value)}>
                <option value="all">All Status</option>
                <option value="published">Published</option>
                <option value="draft">Draft</option>
              </select>
            )}
          </div>
        </div>
      )}

      {loading ? (
        <div className="empty-state">Loading exams...</div>
      ) : tests.length === 0 ? (
        <div className="card empty-state">
          <p>{isAdmin ? "No exams created yet. Upload a document to generate your first test." : "No published exams are available yet. Ask your administrator to publish one."}</p>
          {isAdmin && (
            <button className="btn btn-primary" onClick={onCreateNew}>
              <Plus size={15} /> Create First Exam
            </button>
          )}
        </div>
      ) : filteredTests.length === 0 ? (
        <div className="card empty-state">No exams match your current search/filter.</div>
      ) : isAdmin ? (
        <div className="card">
          <div className="table-wrap">
            <table>
              <thead>
                <tr>
                  <th>Exam</th>
                  <th>Blueprint</th>
                  <th>Complexity</th>
                  <th>Quality</th>
                  <th>Status</th>
                  <th>Attempts</th>
                  <th style={{ textAlign: "right" }}>Actions</th>
                </tr>
              </thead>
              <tbody>
                {filteredTests.map((t) => (
                  <tr key={t.id}>
                    <td>
                      <strong>{t.title}</strong>
                      <div className="muted" style={{ fontSize: 12 }}>
                        {t.examStyle} · {t.sourceFilename} · {formatDate(t.createdAt)}
                      </div>
                    </td>
                    <td>
                      <strong>{t.questionCount} Qs</strong>
                      <div className="muted" style={{ fontSize: 11.5 }}>
                        {t.scenarioCount} scen / {t.definitionCount} def
                      </div>
                    </td>
                    <td>
                      <span className={`badge ${
                        t.complexity === "high" ? "badge-red" : t.complexity === "low" ? "badge-slate" : "badge-amber"
                      }`}>
                        {t.complexity}
                      </span>
                    </td>
                    <td>
                      <span className="badge badge-blue">
                        <Sparkles size={11} /> {t.avgQualityScore.toFixed(1)}
                      </span>
                    </td>
                    <td>
                      <span className={`badge ${t.status === "published" ? "badge-green" : "badge-amber"}`}>
                        {t.status}
                      </span>
                    </td>
                    <td>{t.attemptsCount}</td>
                    <td style={{ textAlign: "right" }}>
                      <div className="flex-row" style={{ justifyContent: "flex-end" }}>
                        <button className="btn btn-secondary btn-sm" onClick={() => handleOpenInspect(t.id)}>
                          <Eye size={13} /> Inspect
                        </button>
                        <button className="btn btn-secondary btn-sm" onClick={() => handleTogglePublish(t)}>
                          <Globe size={13} /> {t.status === "published" ? "Unpublish" : "Publish"}
                        </button>
                        <button className="btn btn-primary btn-sm" onClick={() => handleStart(t.id)}>
                          <Play size={13} /> Preview
                        </button>
                        <button className="btn btn-danger btn-sm" onClick={() => setDeleteTarget(t)}>
                          <Trash2 size={13} />
                        </button>
                      </div>
                    </td>
                  </tr>
                ))}
              </tbody>
            </table>
          </div>
        </div>
      ) : (
        <div className="grid-2">
          {filteredTests.map((t) => {
            const saved = inProgress[t.id];
            return (
            <div key={t.id} className="card" style={{ display: "flex", flexDirection: "column", gap: 12 }}>
              <div className="flex-between">
                <div className="flex-row" style={{ gap: 6 }}>
                  <span className="badge badge-blue">{t.examStyle}</span>
                  {saved && (
                    <span className="badge badge-amber">
                      In Progress · {saved.answeredCount}/{t.questionCount}
                    </span>
                  )}
                </div>
                <span className={`badge ${
                  t.complexity === "high" ? "badge-red" : t.complexity === "low" ? "badge-slate" : "badge-amber"
                }`}>
                  {t.complexity} complexity
                </span>
              </div>
              <div>
                <h3 style={{ margin: "0 0 6px", fontSize: 17 }}>{t.title}</h3>
                <p className="muted" style={{ margin: 0, fontSize: 13 }}>{t.description}</p>
              </div>
              <div className="ratio-bar" style={{ margin: "2px 0" }}>
                <div className="ratio-scenario" style={{ width: `${(t.scenarioCount / Math.max(t.questionCount, 1)) * 100}%` }} />
                <div className="ratio-definition" style={{ width: `${(t.definitionCount / Math.max(t.questionCount, 1)) * 100}%` }} />
              </div>
              <div className="flex-between" style={{ fontSize: 12.5, color: "var(--text-muted)" }}>
                <span><strong>{t.questionCount}</strong> questions ({t.scenarioCount} scenario · {t.definitionCount} def/abbr)</span>
                <span className="flex-row" style={{ gap: 4 }}>
                  <Clock size={13} />
                  {saved ? `${formatDuration(saved.remainingSeconds)} left` : `${t.timeLimitMinutes} min`}
                </span>
              </div>
              <div className="flex-between" style={{ marginTop: "auto", paddingTop: 10, borderTop: "1px solid var(--border)" }}>
                <span style={{ fontSize: 12.5 }}>
                  {t.bestUserScore !== null ? (
                    <span className="flex-row" style={{ gap: 5, color: t.bestUserScore >= t.passingScore ? "var(--success)" : "var(--warning)" }}>
                      <Award size={15} /> Best: <strong>{t.bestUserScore.toFixed(0)}%</strong>
                    </span>
                  ) : (
                    <span className="muted">Pass mark: {t.passingScore}%</span>
                  )}
                </span>
                <div className="flex-row" style={{ gap: 8 }}>
                  {saved && (
                    <button
                      className="btn btn-secondary btn-sm"
                      onClick={() => handleDiscardProgress(t.id)}
                    >
                      Discard
                    </button>
                  )}
                  <button className="btn btn-primary" onClick={() => handleStart(t.id)}>
                    <Play size={14} /> {saved ? "Resume Exam" : t.bestUserScore !== null ? "Retake Exam" : "Start Exam"}
                  </button>
                </div>
              </div>
            </div>
            );
          })}
        </div>
      )}

      <Modal
        open={!!deleteTarget}
        title="Delete Exam?"
        onClose={() => setDeleteTarget(null)}
        footer={
          <>
            <button className="btn btn-secondary" onClick={() => setDeleteTarget(null)}>Cancel</button>
            <button className="btn btn-danger" onClick={confirmDelete}>Delete Exam</button>
          </>
        }
      >
        <p style={{ marginTop: 0 }}>
          Permanently delete <strong>{deleteTarget?.title}</strong>?
        </p>
        <div className="alert alert-info" style={{ marginBottom: 0 }}>
          This will permanently remove all {deleteTarget?.questionCount} questions and {deleteTarget?.attemptsCount} recorded attempt(s) for this exam.
        </div>
      </Modal>
    </div>
  );
};
