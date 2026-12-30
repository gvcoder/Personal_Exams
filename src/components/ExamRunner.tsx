import React, { useEffect, useState, useCallback, useRef, useMemo } from "react";
import { Clock, Flag, ChevronLeft, ChevronRight, Send, X, Strikethrough } from "lucide-react";
import { api } from "../api";
import type { AttemptDetail, TestDetail, User } from "../types";
import { Modal } from "./ConfirmDialog";

interface ShufflePlan {
  questionOrder: number[];
  optionOrders: Record<string, number[]>;
}

type FontScale = "sm" | "md" | "lg";

function shuffleArray<T>(arr: T[]): T[] {
  const out = [...arr];
  for (let i = out.length - 1; i > 0; i--) {
    const j = Math.floor(Math.random() * (i + 1));
    [out[i], out[j]] = [out[j], out[i]];
  }
  return out;
}

function getOrCreateShufflePlan(
  userId: string,
  test: TestDetail
): ShufflePlan {
  const key = `examforge_shuffle_${userId}_${test.summary.id}`;
  try {
    const raw = window.localStorage.getItem(key);
    if (raw) {
      const parsed = JSON.parse(raw) as ShufflePlan;
      if (
        Array.isArray(parsed.questionOrder) &&
        parsed.questionOrder.length === test.questions.length &&
        parsed.optionOrders
      ) {
        return parsed;
      }
    }
  } catch {
    // regenerate below
  }
  const qIndices = test.questions.map((_, i) => i);
  const questionOrder = shuffleArray(qIndices);
  const optionOrders: Record<string, number[]> = {};
  for (const q of test.questions) {
    optionOrders[q.id] = shuffleArray(q.options.map((_, i) => i));
  }
  const plan: ShufflePlan = { questionOrder, optionOrders };
  try {
    window.localStorage.setItem(key, JSON.stringify(plan));
  } catch {
    // ignore storage quota errors
  }
  return plan;
}

function clearShufflePlan(userId: string, testId: string): void {
  try {
    window.localStorage.removeItem(`examforge_shuffle_${userId}_${testId}`);
  } catch {
    // ignore
  }
}

interface Props {
  test: TestDetail;
  user: User;
  onComplete: (attempt: AttemptDetail) => void;
  onExit: () => void;
}

export const ExamRunner: React.FC<Props> = ({ test, user, onComplete, onExit }) => {
  const totalSeconds = Math.max(60, test.summary.timeLimitMinutes * 60);
  const [remaining, setRemaining] = useState(totalSeconds);
  const [index, setIndex] = useState(0);
  const [answers, setAnswers] = useState<Record<string, number>>({});
  const [flagged, setFlagged] = useState<Record<string, boolean>>({});
  const [confirmOpen, setConfirmOpen] = useState(false);
  const [submitting, setSubmitting] = useState(false);
  const [error, setError] = useState<string | null>(null);
  const [hydrated, setHydrated] = useState(false);
  const [resumedBanner, setResumedBanner] = useState(false);
  const [lastSavedLabel, setLastSavedLabel] = useState<string | null>(null);
  const [eliminated, setEliminated] = useState<Record<string, number[]>>({});
  const [fontScale, setFontScale] = useState<FontScale>(() => {
    try {
      const saved = window.localStorage.getItem("examforge_exam_font");
      if (saved === "sm" || saved === "md" || saved === "lg") return saved;
    } catch {
      // ignore
    }
    return "md";
  });
  const submittedRef = useRef(false);

  const shufflePlan = useMemo(
    () => getOrCreateShufflePlan(user.id, test),
    [user.id, test]
  );

  const questions = useMemo(
    () => shufflePlan.questionOrder.map((idx) => test.questions[idx]).filter(Boolean),
    [shufflePlan, test.questions]
  );
  const current = questions[index];
  const currentOptionOrder = current
    ? shufflePlan.optionOrders[current.id] ?? current.options.map((_, i) => i)
    : [];
  const answeredCount = Object.keys(answers).length;
  const flaggedCount = Object.values(flagged).filter(Boolean).length;

  const toggleEliminate = (questionId: string, origOptIdx: number) => {
    setEliminated((prev) => {
      const cur = prev[questionId] ?? [];
      const next = cur.includes(origOptIdx)
        ? cur.filter((x) => x !== origOptIdx)
        : [...cur, origOptIdx];
      return { ...prev, [questionId]: next };
    });
  };

  const setFont = (scale: FontScale) => {
    setFontScale(scale);
    try {
      window.localStorage.setItem("examforge_exam_font", scale);
    } catch {
      // ignore
    }
  };

  const promptFontSize = fontScale === "sm" ? 14.5 : fontScale === "lg" ? 18.5 : 16;
  const optionFontSize = fontScale === "sm" ? 13 : fontScale === "lg" ? 16 : 14;

  const latestRef = useRef({ index, remaining, answers, flagged });
  latestRef.current = { index, remaining, answers, flagged };

  const persistProgress = useCallback(async () => {
    if (submittedRef.current) return;
    const snap = latestRef.current;
    try {
      await api.saveExamProgress({
        testId: test.summary.id,
        currentIndex: snap.index,
        remainingSeconds: Math.max(0, snap.remaining),
        answersJson: JSON.stringify(snap.answers),
        flaggedJson: JSON.stringify(snap.flagged),
      });
      setLastSavedLabel("Saved");
    } catch {
      // Non-fatal: next tick/change retries autosave
    }
  }, [test.summary.id]);

  // Restore any saved in-progress attempt on mount
  useEffect(() => {
    let active = true;
    api
      .getExamProgress(test.summary.id)
      .then((saved) => {
        if (!active || !saved) return;
        try {
          const parsedAns = JSON.parse(saved.answersJson) as Record<string, number>;
          const parsedFlags = JSON.parse(saved.flaggedJson) as Record<string, boolean>;
          if (parsedAns && typeof parsedAns === "object") setAnswers(parsedAns);
          if (parsedFlags && typeof parsedFlags === "object") setFlagged(parsedFlags);
        } catch {
          // Ignore malformed JSON
        }
        if (saved.currentIndex >= 0 && saved.currentIndex < questions.length) {
          setIndex(saved.currentIndex);
        }
        if (saved.remainingSeconds > 5 && saved.remainingSeconds <= totalSeconds) {
          setRemaining(saved.remainingSeconds);
        }
        setResumedBanner(true);
      })
      .catch(() => {})
      .finally(() => {
        if (active) setHydrated(true);
      });
    return () => {
      active = false;
    };
  }, [test.summary.id, questions.length, totalSeconds]);

  // Debounced autosave on answer, flag, or navigation changes
  useEffect(() => {
    if (!hydrated || submittedRef.current) return;
    const t = window.setTimeout(() => {
      void persistProgress();
    }, 350);
    return () => window.clearTimeout(t);
  }, [answers, flagged, index, hydrated, persistProgress]);

  // Periodic timer autosave every 10 seconds
  useEffect(() => {
    if (!hydrated) return;
    const id = window.setInterval(() => {
      void persistProgress();
    }, 10000);
    return () => window.clearInterval(id);
  }, [hydrated, persistProgress]);

  const doSubmit = useCallback(async () => {
    if (submittedRef.current) return;
    submittedRef.current = true;
    setSubmitting(true);
    setConfirmOpen(false);
    setError(null);
    try {
      const elapsed = Math.max(1, totalSeconds - remaining);
      const payload = questions.map((q) => ({
        questionId: q.id,
        selectedIndex: answers[q.id] !== undefined ? answers[q.id] : null,
        flagged: !!flagged[q.id],
      }));
      const result = await api.submitAttempt({
        testId: test.summary.id,
        userId: user.id,
        durationSeconds: elapsed,
        answers: payload,
      });
      clearShufflePlan(user.id, test.summary.id);
      onComplete(result);
    } catch (err) {
      submittedRef.current = false;
      setSubmitting(false);
      setError(String(err));
    }
  }, [answers, flagged, onComplete, questions, remaining, test.summary.id, totalSeconds, user.id]);

  useEffect(() => {
    const id = window.setInterval(() => {
      setRemaining((prev) => {
        if (prev <= 1) {
          window.clearInterval(id);
          return 0;
        }
        return prev - 1;
      });
    }, 1000);
    return () => window.clearInterval(id);
  }, []);

  useEffect(() => {
    if (remaining === 0 && !submittedRef.current) {
      doSubmit();
    }
  }, [remaining, doSubmit]);

  useEffect(() => {
    const onKey = (e: KeyboardEvent) => {
      if (confirmOpen || !current) return;
      if (e.key === "ArrowRight" && index < questions.length - 1) setIndex(index + 1);
      if (e.key === "ArrowLeft" && index > 0) setIndex(index - 1);
      if (e.key.toLowerCase() === "f") {
        setFlagged((prev) => ({ ...prev, [current.id]: !prev[current.id] }));
      }
      const upper = e.key.toUpperCase();
      if (["A", "B", "C", "D"].includes(upper)) {
        const displayIdx = upper.charCodeAt(0) - 65;
        if (displayIdx >= 0 && displayIdx < currentOptionOrder.length) {
          const origOptIdx = currentOptionOrder[displayIdx];
          setAnswers((prev) => ({ ...prev, [current.id]: origOptIdx }));
        }
      }
    };
    window.addEventListener("keydown", onKey);
    return () => window.removeEventListener("keydown", onKey);
  }, [confirmOpen, current, currentOptionOrder, index, questions.length]);

  const mins = Math.floor(remaining / 60);
  const secs = remaining % 60;
  const isLow = remaining < 120;

  if (!current) {
    return (
      <div className="empty-state">
        <p>This exam contains no questions.</p>
        <button className="btn btn-secondary" onClick={onExit}>Back</button>
      </div>
    );
  }

  return (
    <div>
      <div className="page-header" style={{ marginBottom: 16 }}>
        <div>
          <div className="flex-row" style={{ marginBottom: 4 }}>
            <h1 style={{ fontSize: 20 }}>{test.summary.title}</h1>
            <span className="badge badge-blue">{test.summary.examStyle}</span>
          </div>
          <p>
            Question {index + 1} of {questions.length} · Shortcuts: A-D select, ←/→ move, F flag
          </p>
        </div>
        <div className="flex-row">
          <div className="seg-group" title="Adjust exam font size">
            {(["sm", "md", "lg"] as FontScale[]).map((s) => (
              <button
                key={s}
                type="button"
                className={`seg-btn ${fontScale === s ? "active" : ""}`}
                style={{ padding: "5px 9px", fontSize: 12 }}
                onClick={() => setFont(s)}
              >
                {s === "sm" ? "A-" : s === "md" ? "A" : "A+"}
              </button>
            ))}
          </div>
          {lastSavedLabel && (
            <span className="badge badge-green" style={{ fontSize: 11.5 }}>
              {lastSavedLabel}
            </span>
          )}
          <div className={`timer-pill ${isLow ? "low" : ""}`}>
            <Clock size={15} />
            {mins.toString().padStart(2, "0")}:{secs.toString().padStart(2, "0")}
          </div>
          <button
            className="btn btn-ghost btn-sm"
            onClick={async () => {
              await persistProgress();
              onExit();
            }}
          >
            <X size={15} /> Save &amp; Exit
          </button>
        </div>
      </div>

      {resumedBanner && (
        <div className="alert alert-info">
          Resumed your autosaved exam progress. Your answers and timer are saved automatically.
        </div>
      )}
      {error && <div className="alert alert-error">{error}</div>}

      <div className="exam-shell">
        <div className="card" style={{ padding: 26 }}>
          <div className="flex-between" style={{ marginBottom: 16 }}>
            <div className="flex-row">
              <span className="q-rank">Q{index + 1}</span>
              <span className={`badge ${current.qType === "scenario" ? "badge-blue" : "badge-purple"}`}>
                {current.qType === "scenario" ? "Scenario-Based" : "Definition / Abbreviation"}
              </span>
              <span className="badge badge-slate">{current.topic}</span>
              <span className={`badge ${
                current.complexity === "high" ? "badge-red" : current.complexity === "low" ? "badge-slate" : "badge-amber"
              }`}>
                {current.complexity}
              </span>
            </div>
            <button
              className={`btn btn-sm ${flagged[current.id] ? "btn-danger" : "btn-secondary"}`}
              onClick={() => setFlagged((prev) => ({ ...prev, [current.id]: !prev[current.id] }))}
            >
              <Flag size={13} /> {flagged[current.id] ? "Flagged" : "Flag for Review"}
            </button>
          </div>

          <div style={{ fontSize: promptFontSize, fontWeight: 500, lineHeight: 1.6, marginBottom: 22 }}>
            {current.prompt}
          </div>

          <div style={{ fontSize: 11.5, color: "var(--text-muted)", marginBottom: 8 }}>
            Questions &amp; options are shuffled per attempt. Right-click or use the strike icon to eliminate options.
          </div>

          <div>
            {currentOptionOrder.map((origIdx, displayIdx) => {
              const opt = current.options[origIdx];
              const selected = answers[current.id] === origIdx;
              const isEliminated = (eliminated[current.id] ?? []).includes(origIdx);
              return (
                <div
                  key={origIdx}
                  className={`exam-option ${selected ? "selected" : ""}`}
                  style={{
                    fontSize: optionFontSize,
                    opacity: isEliminated ? 0.52 : 1,
                    alignItems: "center",
                  }}
                  role="button"
                  tabIndex={0}
                  onClick={() => setAnswers((prev) => ({ ...prev, [current.id]: origIdx }))}
                  onKeyDown={(e) => {
                    if (e.key === "Enter" || e.key === " ") {
                      e.preventDefault();
                      setAnswers((prev) => ({ ...prev, [current.id]: origIdx }));
                    }
                  }}
                  onContextMenu={(e) => {
                    e.preventDefault();
                    toggleEliminate(current.id, origIdx);
                  }}
                >
                  <span className="opt-letter">{String.fromCharCode(65 + displayIdx)}</span>
                  <span
                    style={{
                      flex: 1,
                      textDecoration: isEliminated ? "line-through" : "none",
                    }}
                  >
                    {opt}
                  </span>
                  <button
                    type="button"
                    className="btn btn-ghost btn-sm"
                    title={isEliminated ? "Restore option" : "Eliminate option (strikethrough)"}
                    style={{ padding: "4px 6px", flexShrink: 0 }}
                    onClick={(e) => {
                      e.stopPropagation();
                      toggleEliminate(current.id, origIdx);
                    }}
                  >
                    <Strikethrough size={14} />
                  </button>
                </div>
              );
            })}
          </div>

          <div className="flex-between" style={{ marginTop: 22, paddingTop: 16, borderTop: "1px solid var(--border)" }}>
            <button
              className="btn btn-secondary"
              disabled={index === 0}
              onClick={() => setIndex(index - 1)}
            >
              <ChevronLeft size={16} /> Previous
            </button>

            {index < questions.length - 1 ? (
              <button className="btn btn-primary" onClick={() => setIndex(index + 1)}>
                Next <ChevronRight size={16} />
              </button>
            ) : (
              <button className="btn btn-success" onClick={() => setConfirmOpen(true)} disabled={submitting}>
                <Send size={15} /> Submit Exam
              </button>
            )}
          </div>
        </div>

        <div className="card">
          <div className="card-header">
            <h3 className="card-title">Question Navigator</h3>
          </div>
          <div style={{ fontSize: 12.5, color: "var(--text-muted)", marginBottom: 12 }}>
            Answered: <strong>{answeredCount}/{questions.length}</strong> · Flagged: <strong>{flaggedCount}</strong>
          </div>
          <div className="q-grid" style={{ marginBottom: 18 }}>
            {questions.map((q, i) => {
              const cls = [
                "q-dot",
                i === index ? "current" : answers[q.id] !== undefined ? "answered" : "",
                flagged[q.id] ? "flagged" : "",
              ].join(" ");
              return (
                <button key={q.id} className={cls} onClick={() => setIndex(i)}>
                  {i + 1}
                </button>
              );
            })}
          </div>
          <button
            className="btn btn-success"
            style={{ width: "100%" }}
            onClick={() => setConfirmOpen(true)}
            disabled={submitting}
          >
            <Send size={15} /> {submitting ? "Scoring..." : "Finish & Submit Exam"}
          </button>
        </div>
      </div>

      <Modal
        open={confirmOpen}
        title="Submit Exam?"
        onClose={() => setConfirmOpen(false)}
        footer={
          <>
            <button className="btn btn-secondary" onClick={() => setConfirmOpen(false)}>Keep Reviewing</button>
            <button className="btn btn-success" onClick={doSubmit} disabled={submitting}>
              {submitting ? "Submitting..." : "Confirm & Submit"}
            </button>
          </>
        }
      >
        <p style={{ marginTop: 0 }}>
          You have answered <strong>{answeredCount}</strong> of <strong>{questions.length}</strong> questions
          {flaggedCount > 0 ? ` (${flaggedCount} flagged for review)` : ""}.
        </p>
        {answeredCount < questions.length && (
          <div className="alert alert-info" style={{ marginBottom: 0 }}>
            {questions.length - answeredCount} unanswered question(s) will be scored as incorrect.
          </div>
        )}
      </Modal>
    </div>
  );
};
