import React, { useState } from "react";
import { ArrowLeft, CheckCircle2, XCircle, Clock, Flag, Download } from "lucide-react";
import { downloadCsv, formatDate, formatDuration } from "../api";
import type { AttemptDetail } from "../types";

interface Props {
  attempt: AttemptDetail;
  onBack: () => void;
}

export const ResultsReview: React.FC<Props> = ({ attempt, onBack }) => {
  const s = attempt.summary;
  const [filter, setFilter] = useState<"all" | "wrong" | "scenario" | "definition">("all");

  const scPct = s.scenarioTotal > 0 ? (s.scenarioCorrect / s.scenarioTotal) * 100 : 0;
  const defPct = s.definitionTotal > 0 ? (s.definitionCorrect / s.definitionTotal) * 100 : 0;

  const shown = attempt.answers.filter((a) => {
    if (filter === "wrong") return !a.isCorrect;
    if (filter === "scenario") return a.question.qType === "scenario";
    if (filter === "definition") return a.question.qType === "definition";
    return true;
  });

  return (
    <div>
      <div className="page-header">
        <div>
          <div className="flex-row" style={{ marginBottom: 4 }}>
            <h1>{s.testTitle}</h1>
            <span className={`badge ${s.passed ? "badge-green" : "badge-red"}`}>
              {s.passed ? "PASSED" : "FAILED"}
            </span>
          </div>
          <p>
            Candidate: <strong>{s.userFullName}</strong> (@{s.username}) · Submitted {formatDate(s.submittedAt)}
          </p>
        </div>
        <div className="flex-row">
          <button
            className="btn btn-secondary"
            onClick={() =>
              downloadCsv(
                `examforge_result_${s.username}_${s.id.slice(0, 8)}.csv`,
                ["Rank", "Type", "Complexity", "Topic", "Question", "Selected Answer", "Correct Answer", "Is Correct", "Flagged", "Explanation"],
                attempt.answers.map((item) => [
                  item.question.rankOrder,
                  item.question.qType,
                  item.question.complexity,
                  item.question.topic,
                  item.question.prompt,
                  item.selectedIndex !== null ? item.question.options[item.selectedIndex] ?? "" : "(Unanswered)",
                  item.question.options[item.question.correctIndex] ?? "",
                  item.isCorrect ? "Yes" : "No",
                  item.flagged ? "Yes" : "No",
                  item.question.explanation,
                ])
              )
            }
          >
            <Download size={15} /> Export CSV
          </button>
          <button className="btn btn-secondary" onClick={onBack}>
            <ArrowLeft size={15} /> Back
          </button>
        </div>
      </div>

      <div className="kpi-grid">
        <div className="kpi-card">
          <div className="kpi-label">Final Score</div>
          <div className="kpi-value" style={{ color: s.passed ? "var(--success)" : "var(--danger)" }}>
            {s.scorePercent.toFixed(1)}%
          </div>
          <div className="kpi-sub">{s.correctCount} / {s.totalQuestions} correct</div>
        </div>
        <div className="kpi-card">
          <div className="kpi-label">Scenario Accuracy (70%)</div>
          <div className="kpi-value" style={{ color: "var(--primary)" }}>{scPct.toFixed(0)}%</div>
          <div className="kpi-sub">{s.scenarioCorrect} / {s.scenarioTotal} correct</div>
        </div>
        <div className="kpi-card">
          <div className="kpi-label">Def &amp; Abbr Accuracy (30%)</div>
          <div className="kpi-value" style={{ color: "var(--purple)" }}>{defPct.toFixed(0)}%</div>
          <div className="kpi-sub">{s.definitionCorrect} / {s.definitionTotal} correct</div>
        </div>
        <div className="kpi-card">
          <div className="kpi-label">Completion Time</div>
          <div className="kpi-value" style={{ display: "flex", alignItems: "center", gap: 6 }}>
            <Clock size={20} color="#64748b" />
            {formatDuration(s.durationSeconds)}
          </div>
          <div className="kpi-sub">Saved permanently in SQLite</div>
        </div>
      </div>

      <div className="flex-between" style={{ marginBottom: 14 }}>
        <div className="seg-group">
          <button className={`seg-btn ${filter === "all" ? "active" : ""}`} onClick={() => setFilter("all")}>
            All ({attempt.answers.length})
          </button>
          <button className={`seg-btn ${filter === "wrong" ? "active" : ""}`} onClick={() => setFilter("wrong")}>
            Incorrect ({attempt.answers.filter((a) => !a.isCorrect).length})
          </button>
          <button className={`seg-btn ${filter === "scenario" ? "active" : ""}`} onClick={() => setFilter("scenario")}>
            Scenario ({s.scenarioTotal})
          </button>
          <button className={`seg-btn ${filter === "definition" ? "active" : ""}`} onClick={() => setFilter("definition")}>
            Def / Abbr ({s.definitionTotal})
          </button>
        </div>
      </div>

      {shown.map((item) => {
        const q = item.question;
        return (
          <div key={q.id} className="q-card">
            <div className="q-card-top">
              <div className="flex-row">
                <span className="q-rank">#{q.rankOrder}</span>
                <span className={`badge ${item.isCorrect ? "badge-green" : "badge-red"}`}>
                  {item.isCorrect ? <CheckCircle2 size={12} /> : <XCircle size={12} />}
                  {item.isCorrect ? "Correct" : "Incorrect"}
                </span>
                <span className={`badge ${q.qType === "scenario" ? "badge-blue" : "badge-purple"}`}>
                  {q.qType === "scenario" ? "Scenario" : "Definition / Abbr"}
                </span>
                <span className="badge badge-slate">{q.topic}</span>
                {item.flagged && (
                  <span className="badge badge-amber"><Flag size={11} /> Flagged</span>
                )}
              </div>
            </div>

            <div style={{ fontWeight: 500, lineHeight: 1.5, marginBottom: 8 }}>{q.prompt}</div>

            <div className="q-options">
              {q.options.map((opt, idx) => {
                const isCorrectOpt = idx === q.correctIndex;
                const isUserPick = idx === item.selectedIndex;
                let cls = "q-opt";
                if (isCorrectOpt) cls += " correct";
                else if (isUserPick && !item.isCorrect) cls += " wrong";
                return (
                  <div key={idx} className={cls}>
                    <strong>{String.fromCharCode(65 + idx)}.</strong>
                    <span style={{ flex: 1 }}>{opt}</span>
                    {isUserPick && <span className="badge badge-slate">Your Answer</span>}
                    {isCorrectOpt && <span className="badge badge-green">Correct</span>}
                  </div>
                );
              })}
            </div>

            <div style={{ fontSize: 12.5, color: "var(--text-muted)", marginTop: 8 }}>
              <strong>Explanation:</strong> {q.explanation}
            </div>
          </div>
        );
      })}
    </div>
  );
};
