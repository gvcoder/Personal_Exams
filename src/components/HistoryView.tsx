import React, { useEffect, useState } from "react";
import { api, formatDate, formatDuration } from "../api";
import type { AttemptSummary, User } from "../types";

interface Props {
  user: User;
  onInspectAttempt: (attemptId: string) => void;
}

export const HistoryView: React.FC<Props> = ({ user, onInspectAttempt }) => {
  const [attempts, setAttempts] = useState<AttemptSummary[]>([]);
  const [loading, setLoading] = useState(true);

  useEffect(() => {
    api
      .listAttempts(user.id)
      .then(setAttempts)
      .finally(() => setLoading(false));
  }, [user.id]);

  return (
    <div>
      <div className="page-header">
        <div>
          <h1>My Test History</h1>
          <p>All past exam attempts saved locally in SQLite for future reference and review.</p>
        </div>
      </div>

      <div className="card">
        {loading ? (
          <div className="empty-state">Loading history...</div>
        ) : attempts.length === 0 ? (
          <div className="empty-state">You have not taken any exams yet.</div>
        ) : (
          <div className="table-wrap">
            <table>
              <thead>
                <tr>
                  <th>Exam</th>
                  <th>Score</th>
                  <th>Scenario / Def</th>
                  <th>Result</th>
                  <th>Duration</th>
                  <th>Submitted</th>
                  <th />
                </tr>
              </thead>
              <tbody>
                {attempts.map((a) => (
                  <tr key={a.id}>
                    <td>
                      <strong>{a.testTitle}</strong>
                      <div className="muted" style={{ fontSize: 11.5 }}>{a.examStyle}</div>
                    </td>
                    <td><strong>{a.scorePercent.toFixed(0)}%</strong> ({a.correctCount}/{a.totalQuestions})</td>
                    <td className="muted">{a.scenarioCorrect}/{a.scenarioTotal} · {a.definitionCorrect}/{a.definitionTotal}</td>
                    <td>
                      <span className={`badge ${a.passed ? "badge-green" : "badge-red"}`}>
                        {a.passed ? "PASS" : "FAIL"}
                      </span>
                    </td>
                    <td className="muted">{formatDuration(a.durationSeconds)}</td>
                    <td className="muted">{formatDate(a.submittedAt)}</td>
                    <td style={{ textAlign: "right" }}>
                      <button className="btn btn-secondary btn-sm" onClick={() => onInspectAttempt(a.id)}>
                        Review Answers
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
