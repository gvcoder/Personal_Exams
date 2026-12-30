import React, { useEffect, useState } from "react";
import { Trophy, Clock, Target, Download, Search } from "lucide-react";
import { api, downloadCsv, formatDate, formatDuration } from "../api";
import type { AttemptSummary, LeaderboardEntry, TestSummary } from "../types";

interface Props {
  onInspectAttempt: (attemptId: string) => void;
}

export const Leaderboard: React.FC<Props> = ({ onInspectAttempt }) => {
  const [tests, setTests] = useState<TestSummary[]>([]);
  const [selectedTestId, setSelectedTestId] = useState<string>("");
  const [entries, setEntries] = useState<LeaderboardEntry[]>([]);
  const [attempts, setAttempts] = useState<AttemptSummary[]>([]);
  const [selectedUserId, setSelectedUserId] = useState<string | null>(null);
  const [searchQuery, setSearchQuery] = useState("");
  const [loading, setLoading] = useState(true);

  useEffect(() => {
    api.listTests(false).then(setTests).catch(() => {});
  }, []);

  useEffect(() => {
    let active = true;
    setLoading(true);
    const tid = selectedTestId || undefined;
    Promise.all([
      api.getLeaderboard(tid),
      api.listAttempts(selectedUserId ?? undefined, tid),
    ])
      .then(([lb, att]) => {
        if (!active) return;
        setEntries(lb);
        setAttempts(att);
      })
      .finally(() => active && setLoading(false));
    return () => {
      active = false;
    };
  }, [selectedTestId, selectedUserId]);

  const q = searchQuery.trim().toLowerCase();
  const filteredEntries = entries.filter(
    (e) =>
      !q ||
      e.fullName.toLowerCase().includes(q) ||
      e.username.toLowerCase().includes(q)
  );
  const filteredAttempts = attempts.filter(
    (a) =>
      !q ||
      a.userFullName.toLowerCase().includes(q) ||
      a.username.toLowerCase().includes(q) ||
      a.testTitle.toLowerCase().includes(q)
  );

  return (
    <div>
      <div className="page-header">
        <div>
          <h1>Admin Leaderboard</h1>
          <p>Rankings based on average score, best score, scenario vs. definition accuracy, and completion speed.</p>
        </div>
        <div className="flex-row" style={{ flexWrap: "wrap" }}>
          <div style={{ position: "relative", width: 220 }}>
            <Search size={14} style={{ position: "absolute", left: 10, top: "50%", transform: "translateY(-50%)", color: "var(--text-muted)" }} />
            <input
              className="input"
              style={{ paddingLeft: 32 }}
              value={searchQuery}
              onChange={(e) => setSearchQuery(e.target.value)}
              placeholder="Search candidate or exam..."
            />
          </div>
          <select
            className="select"
            style={{ width: 240 }}
            value={selectedTestId}
            onChange={(e) => setSelectedTestId(e.target.value)}
          >
            <option value="">All Exams (Global Ranking)</option>
            {tests.map((t) => (
              <option key={t.id} value={t.id}>{t.title}</option>
            ))}
          </select>
          {selectedUserId && (
            <button className="btn btn-secondary btn-sm" onClick={() => setSelectedUserId(null)}>
              Clear User Filter
            </button>
          )}
        </div>
      </div>

      <div className="card" style={{ marginBottom: 20 }}>
        <div className="card-header">
          <h3 className="card-title"><Trophy size={16} color="#d97706" /> Candidate Rankings</h3>
          <div className="flex-row">
            <span className="muted" style={{ fontSize: 12.5 }}>{entries.length} ranked candidate(s)</span>
            <button
              className="btn btn-secondary btn-sm"
              disabled={entries.length === 0}
              onClick={() =>
                downloadCsv(
                  "examforge_leaderboard.csv",
                  ["Rank", "Full Name", "Username", "Avg Score (%)", "Best Score (%)", "Passed", "Tests Taken", "Scenario Accuracy (%)", "Def/Abbr Accuracy (%)", "Avg Time (s)", "Last Attempt"],
                  entries.map((e) => [
                    e.rank,
                    e.fullName,
                    e.username,
                    e.avgScore.toFixed(1),
                    e.bestScore.toFixed(1),
                    e.passedCount,
                    e.testsTaken,
                    e.scenarioAccuracy.toFixed(1),
                    e.definitionAccuracy.toFixed(1),
                    e.avgDurationSeconds,
                    e.lastAttemptAt,
                  ])
                )
              }
            >
              <Download size={13} /> Export CSV
            </button>
          </div>
        </div>

        {loading ? (
          <div className="empty-state">Calculating rankings...</div>
        ) : filteredEntries.length === 0 ? (
          <div className="empty-state">No completed attempts match this filter.</div>
        ) : (
          <div className="table-wrap">
            <table>
              <thead>
                <tr>
                  <th>Rank</th>
                  <th>Candidate</th>
                  <th>Avg Score</th>
                  <th>Best Score</th>
                  <th>Passed / Taken</th>
                  <th><Target size={12} style={{ verticalAlign: -1 }} /> Scenario Acc</th>
                  <th>Def / Abbr Acc</th>
                  <th><Clock size={12} style={{ verticalAlign: -1 }} /> Avg Time</th>
                  <th />
                </tr>
              </thead>
              <tbody>
                {filteredEntries.map((e) => (
                  <tr
                    key={e.userId}
                    style={selectedUserId === e.userId ? { background: "var(--primary-soft)" } : undefined}
                  >
                    <td>
                      <span className={`rank-medal ${e.rank <= 3 ? `rank-${e.rank}` : "rank-n"}`}>
                        {e.rank}
                      </span>
                    </td>
                    <td>
                      <strong>{e.fullName}</strong>
                      <div className="muted" style={{ fontSize: 12 }}>@{e.username}</div>
                    </td>
                    <td>
                      <strong style={{ fontSize: 15, color: e.avgScore >= 70 ? "var(--success)" : "var(--warning)" }}>
                        {e.avgScore.toFixed(1)}%
                      </strong>
                    </td>
                    <td>{e.bestScore.toFixed(0)}%</td>
                    <td>{e.passedCount} / {e.testsTaken}</td>
                    <td><span className="badge badge-blue">{e.scenarioAccuracy.toFixed(0)}%</span></td>
                    <td><span className="badge badge-purple">{e.definitionAccuracy.toFixed(0)}%</span></td>
                    <td className="muted">{formatDuration(e.avgDurationSeconds)}</td>
                    <td style={{ textAlign: "right" }}>
                      <button
                        className="btn btn-secondary btn-sm"
                        onClick={() => setSelectedUserId(selectedUserId === e.userId ? null : e.userId)}
                      >
                        {selectedUserId === e.userId ? "Showing" : "History"}
                      </button>
                    </td>
                  </tr>
                ))}
              </tbody>
            </table>
          </div>
        )}
      </div>

      <div className="card">
        <div className="card-header">
          <h3 className="card-title">Stored Attempt Records</h3>
          <div className="flex-row">
            <span className="muted" style={{ fontSize: 12.5 }}>{attempts.length} record(s)</span>
            <button
              className="btn btn-secondary btn-sm"
              disabled={attempts.length === 0}
              onClick={() =>
                downloadCsv(
                  "examforge_attempts.csv",
                  ["Candidate", "Username", "Exam", "Style", "Correct", "Total", "Score (%)", "Passed", "Scenario Correct", "Scenario Total", "Def Correct", "Def Total", "Duration (s)", "Submitted At"],
                  attempts.map((a) => [
                    a.userFullName,
                    a.username,
                    a.testTitle,
                    a.examStyle,
                    a.correctCount,
                    a.totalQuestions,
                    a.scorePercent.toFixed(1),
                    a.passed ? "PASS" : "FAIL",
                    a.scenarioCorrect,
                    a.scenarioTotal,
                    a.definitionCorrect,
                    a.definitionTotal,
                    a.durationSeconds,
                    a.submittedAt,
                  ])
                )
              }
            >
              <Download size={13} /> Export CSV
            </button>
          </div>
        </div>
        {filteredAttempts.length === 0 ? (
          <div className="empty-state">No attempts found.</div>
        ) : (
          <div className="table-wrap">
            <table>
              <thead>
                <tr>
                  <th>Candidate</th>
                  <th>Exam</th>
                  <th>Score</th>
                  <th>Result</th>
                  <th>Duration</th>
                  <th>Date</th>
                  <th />
                </tr>
              </thead>
              <tbody>
                {filteredAttempts.map((a) => (
                  <tr key={a.id}>
                    <td><strong>{a.userFullName}</strong></td>
                    <td>{a.testTitle}</td>
                    <td><strong>{a.scorePercent.toFixed(0)}%</strong> ({a.correctCount}/{a.totalQuestions})</td>
                    <td>
                      <span className={`badge ${a.passed ? "badge-green" : "badge-red"}`}>
                        {a.passed ? "PASS" : "FAIL"}
                      </span>
                    </td>
                    <td className="muted">{formatDuration(a.durationSeconds)}</td>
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
