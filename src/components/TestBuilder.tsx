import React, { useRef, useState } from "react";
import {
  Upload,
  Sparkles,
  FileText,
  CheckCircle2,
  AlertTriangle,
  ShieldAlert,
  Edit3,
  Trash2,
  Globe,
  RotateCcw,
  RefreshCw,
} from "lucide-react";
import { api, fileToBase64 } from "../api";
import type {
  ComplexityLevel,
  Question,
  QuestionType,
  TestComplexity,
  TestDetail,
  User,
  ValidationSummary,
} from "../types";
import { Modal } from "./ConfirmDialog";

interface Props {
  currentUser: User;
  initialTest?: TestDetail | null;
  onDone: () => void;
  onToast: (msg: string) => void;
}

export const TestBuilder: React.FC<Props> = ({
  currentUser,
  initialTest,
  onDone,
  onToast,
}) => {
  const fileInputRef = useRef<HTMLInputElement>(null);
  const [dragActive, setDragActive] = useState(false);

  const [title, setTitle] = useState("");
  const [description, setDescription] = useState("");
  const [examStyle, setExamStyle] = useState("AWS Certification");
  const [questionCount, setQuestionCount] = useState<number>(10);
  const [complexity, setComplexity] = useState<TestComplexity>("medium");
  const [timeLimitMinutes, setTimeLimitMinutes] = useState<number>(20);
  const [passingScore, setPassingScore] = useState<number>(70);

  const [sourceFilename, setSourceFilename] = useState("pasted-notes.txt");
  const [sourceType, setSourceType] = useState("paste");
  const [sourceText, setSourceText] = useState("");
  const [extracting, setExtracting] = useState(false);
  const [generating, setGenerating] = useState(false);
  const [error, setError] = useState<string | null>(null);

  const [createdTest, setCreatedTest] = useState<TestDetail | null>(initialTest ?? null);
  const [validation, setValidation] = useState<ValidationSummary | null>(null);
  const [fallbackNotice, setFallbackNotice] = useState<string | null>(null);
  const [regenId, setRegenId] = useState<string | null>(null);
  const [filterType, setFilterType] = useState<"all" | "scenario" | "definition">("all");

  // Edit question modal state
  const [editingQ, setEditingQ] = useState<Question | null>(null);
  const [deleteQTarget, setDeleteQTarget] = useState<Question | null>(null);
  const [qPrompt, setQPrompt] = useState("");
  const [qOptions, setQOptions] = useState<string[]>(["", "", "", ""]);
  const [qCorrect, setQCorrect] = useState(0);
  const [qExplanation, setQExplanation] = useState("");
  const [qType, setQType] = useState<QuestionType>("scenario");
  const [qComplexity, setQComplexity] = useState<ComplexityLevel>("medium");
  const [qTopic, setQTopic] = useState("");

  const scenarioTarget = Math.round(questionCount * 0.7);
  const defTarget = questionCount - scenarioTarget;

  const handleFile = async (file: File) => {
    setError(null);
    setExtracting(true);
    try {
      const base64 = await fileToBase64(file);
      const doc = await api.extractDocumentText(file.name, base64);
      setSourceFilename(doc.fileName);
      setSourceType(doc.sourceType);
      setSourceText(doc.text);
      if (!title.trim()) {
        setTitle(file.name.replace(/\.(txt|md|docx|pdf|csv)$/i, "").replace(/[-_]+/g, " "));
      }
      onToast(`Extracted ${doc.wordCount.toLocaleString()} words from ${doc.fileName}.`);
    } catch (err) {
      setError(String(err));
    } finally {
      setExtracting(false);
    }
  };

  const handleGenerate = async (e: React.FormEvent) => {
    e.preventDefault();
    setError(null);
    if (!title.trim()) {
      setError("Please provide an exam title.");
      return;
    }
    if (sourceText.trim().length < 40) {
      setError("Please upload a TXT/DOCX/PDF file or paste at least 40 characters of source text.");
      return;
    }
    setGenerating(true);
    try {
      const res = await api.generateTest({
        title: title.trim(),
        description: description.trim() || `${examStyle} practice test generated from ${sourceFilename}.`,
        sourceFilename,
        sourceType,
        sourceText,
        examStyle,
        questionCount,
        complexity,
        timeLimitMinutes,
        passingScore,
        createdBy: currentUser.id,
      });
      setCreatedTest(res.test);
      setValidation(res.validation);
      setFallbackNotice(res.validation.fallbackReason ?? null);
      onToast(`Generated, validated & ranked ${res.test.questions.length} questions.`);
    } catch (err) {
      setError(String(err));
    } finally {
      setGenerating(false);
    }
  };

  const openEditQuestion = (q: Question) => {
    setEditingQ(q);
    setQPrompt(q.prompt);
    setQOptions([...q.options]);
    setQCorrect(q.correctIndex);
    setQExplanation(q.explanation);
    setQType(q.qType);
    setQComplexity(q.complexity);
    setQTopic(q.topic);
  };

  const saveQuestion = async (e: React.FormEvent) => {
    e.preventDefault();
    if (!editingQ || !createdTest) return;
    try {
      await api.updateQuestion({
        id: editingQ.id,
        qType,
        complexity: qComplexity,
        topic: qTopic,
        prompt: qPrompt,
        options: qOptions,
        correctIndex: qCorrect,
        explanation: qExplanation,
      });
      const updated = await api.getTestDetail(createdTest.summary.id);
      setCreatedTest(updated);
      setEditingQ(null);
      onToast("Question updated and marked valid.");
    } catch (err) {
      setError(String(err));
    }
  };

  const regenerateQuestion = async (qid: string) => {
    if (!createdTest) return;
    setError(null);
    setRegenId(qid);
    try {
      const res = await api.regenerateQuestion(qid);
      setCreatedTest(res.test);
      setFallbackNotice(res.fallbackReason ?? null);
      onToast(`Question regenerated via ${res.engineUsed} and test re-ranked.`);
    } catch (err) {
      setError(String(err));
    } finally {
      setRegenId(null);
    }
  };

  const confirmRemoveQuestion = async () => {
    if (!createdTest || !deleteQTarget) return;
    try {
      await api.deleteQuestion(deleteQTarget.id);
      const updated = await api.getTestDetail(createdTest.summary.id);
      setCreatedTest(updated);
      setDeleteQTarget(null);
      onToast("Question removed from test.");
    } catch (err) {
      setError(String(err));
      setDeleteQTarget(null);
    }
  };

  const togglePublish = async () => {
    if (!createdTest) return;
    const next = createdTest.summary.status === "published" ? "draft" : "published";
    try {
      await api.updateTestStatus(createdTest.summary.id, next);
      const updated = await api.getTestDetail(createdTest.summary.id);
      setCreatedTest(updated);
      onToast(
        next === "published"
          ? "Exam published! Candidates can now log in and take it."
          : "Exam moved back to draft."
      );
    } catch (err) {
      setError(String(err));
    }
  };

  if (createdTest) {
    const s = createdTest.summary;
    const shown = createdTest.questions.filter((q) =>
      filterType === "all" ? true : q.qType === filterType
    );
    const validCount =
      validation?.validCount ??
      createdTest.questions.filter((q) => q.validationStatus === "valid").length;
    const warnCount =
      validation?.warningCount ??
      createdTest.questions.filter((q) => q.validationStatus === "warning").length;
    const flagCount =
      validation?.flaggedCount ??
      createdTest.questions.filter((q) => q.validationStatus === "flagged").length;
    const scenarioPct = s.questionCount > 0 ? (s.scenarioCount / s.questionCount) * 100 : 0;

    return (
      <div>
        <div className="page-header">
          <div>
            <div className="flex-row" style={{ marginBottom: 4 }}>
              <h1>{s.title}</h1>
              <span className={`badge ${s.status === "published" ? "badge-green" : "badge-amber"}`}>
                {s.status === "published" ? "Published" : "Draft"}
              </span>
            </div>
            <p>
              {s.examStyle} · {s.sourceFilename} · Engine: <strong>{s.aiEngineUsed}</strong>
            </p>
          </div>
          <div className="flex-row">
            <button className="btn btn-secondary" onClick={onDone}>
              Back to Exams
            </button>
            <button
              className="btn btn-ghost"
              onClick={() => {
                setCreatedTest(null);
                setValidation(null);
              }}
            >
              <RotateCcw size={15} /> New Test
            </button>
            <button
              className={`btn ${s.status === "published" ? "btn-secondary" : "btn-success"}`}
              onClick={togglePublish}
            >
              <Globe size={15} />
              {s.status === "published" ? "Unpublish" : "Publish Exam"}
            </button>
          </div>
        </div>

        {fallbackNotice && (
          <div className="alert alert-info" style={{ borderColor: "#fcd34d", background: "#fffbeb", color: "#92400e" }}>
            <AlertTriangle size={16} style={{ flexShrink: 0, marginTop: 1 }} />
            <div>
              <strong>AI Fallback Used:</strong> {fallbackNotice}
            </div>
          </div>
        )}
        {error && <div className="alert alert-error">{error}</div>}

        <div className="kpi-grid">
          <div className="kpi-card">
            <div className="kpi-label">Avg Quality Rank Score</div>
            <div className="kpi-value">{s.avgQualityScore.toFixed(1)}<span style={{ fontSize: 15, color: "#64748b" }}>/100</span></div>
            <div className="kpi-sub">Sorted highest rank first</div>
          </div>
          <div className="kpi-card">
            <div className="kpi-label">70 / 30 Distribution</div>
            <div className="kpi-value">{s.scenarioCount} / {s.definitionCount}</div>
            <div className="kpi-sub">{scenarioPct.toFixed(0)}% scenario · {(100 - scenarioPct).toFixed(0)}% def/abbr</div>
          </div>
          <div className="kpi-card">
            <div className="kpi-label">Validation Health</div>
            <div className="kpi-value" style={{ color: "var(--success)" }}>{validCount} Valid</div>
            <div className="kpi-sub">{warnCount} warnings · {flagCount} flagged</div>
          </div>
          <div className="kpi-card">
            <div className="kpi-label">Exam Rules</div>
            <div className="kpi-value">{s.timeLimitMinutes}m</div>
            <div className="kpi-sub">Pass: {s.passingScore}% · {s.complexity} complexity</div>
          </div>
        </div>

        <div className="flex-between" style={{ marginBottom: 14 }}>
          <div className="seg-group">
            <button className={`seg-btn ${filterType === "all" ? "active" : ""}`} onClick={() => setFilterType("all")}>
              All ({s.questionCount})
            </button>
            <button className={`seg-btn ${filterType === "scenario" ? "active" : ""}`} onClick={() => setFilterType("scenario")}>
              Scenario ({s.scenarioCount})
            </button>
            <button className={`seg-btn ${filterType === "definition" ? "active" : ""}`} onClick={() => setFilterType("definition")}>
              Definitions &amp; Abbr ({s.definitionCount})
            </button>
          </div>
          <span className="muted" style={{ fontSize: 12.5 }}>
            Questions are automatically validated, de-duplicated, and ranked by quality score.
          </span>
        </div>

        {shown.map((q) => (
          <div key={q.id} className="q-card">
            <div className="q-card-top">
              <div className="flex-row" style={{ flexWrap: "wrap" }}>
                <span className="q-rank">Rank #{q.rankOrder}</span>
                <span className={`badge ${q.qType === "scenario" ? "badge-blue" : "badge-purple"}`}>
                  {q.qType === "scenario" ? "Scenario" : "Definition / Abbr"}
                </span>
                <span className={`badge ${
                  q.complexity === "high" ? "badge-red" : q.complexity === "medium" ? "badge-amber" : "badge-slate"
                }`}>
                  {q.complexity}
                </span>
                <span className="badge badge-slate">{q.topic}</span>
                <span className={`badge ${
                  q.validationStatus === "valid"
                    ? "badge-green"
                    : q.validationStatus === "warning"
                    ? "badge-amber"
                    : "badge-red"
                }`}>
                  {q.validationStatus === "valid" ? (
                    <CheckCircle2 size={12} />
                  ) : q.validationStatus === "warning" ? (
                    <AlertTriangle size={12} />
                  ) : (
                    <ShieldAlert size={12} />
                  )}
                  Score {q.qualityScore.toFixed(1)} · {q.validationStatus}
                </span>
              </div>
              <div className="flex-row">
                <button
                  className="btn btn-secondary btn-sm"
                  onClick={() => regenerateQuestion(q.id)}
                  disabled={regenId === q.id}
                  title="Regenerate this question and re-rank"
                >
                  <RefreshCw size={13} /> {regenId === q.id ? "Regen..." : "Regenerate"}
                </button>
                <button className="btn btn-secondary btn-sm" onClick={() => openEditQuestion(q)}>
                  <Edit3 size={13} /> Edit
                </button>
                <button className="btn btn-danger btn-sm" onClick={() => setDeleteQTarget(q)}>
                  <Trash2 size={13} />
                </button>
              </div>
            </div>

            <div style={{ fontWeight: 500, lineHeight: 1.5, marginBottom: 8 }}>{q.prompt}</div>

            <div className="q-options">
              {q.options.map((opt, idx) => (
                <div key={idx} className={`q-opt ${idx === q.correctIndex ? "correct" : ""}`}>
                  <strong>{String.fromCharCode(65 + idx)}.</strong>
                  <span>{opt}</span>
                </div>
              ))}
            </div>

            <div style={{ fontSize: 12.5, color: "var(--text-muted)", marginTop: 8 }}>
              <strong>Explanation:</strong> {q.explanation}
            </div>
            {q.validationNotes.length > 0 && (
              <div style={{ fontSize: 11.5, color: "#64748b", marginTop: 6 }}>
                <strong>Validation checks:</strong> {q.validationNotes.join(" · ")}
              </div>
            )}
          </div>
        ))}

        <Modal
          open={!!editingQ}
          title={editingQ ? `Edit Question (Rank #${editingQ.rankOrder})` : "Edit Question"}
          width="660px"
          onClose={() => setEditingQ(null)}
          footer={
            <>
              <button className="btn btn-secondary" onClick={() => setEditingQ(null)}>Cancel</button>
              <button className="btn btn-primary" form="edit-q-form" type="submit">Save Question</button>
            </>
          }
        >
          <form id="edit-q-form" onSubmit={saveQuestion}>
            <div className="form-row-3">
              <div className="field">
                <label>Type</label>
                <select className="select" value={qType} onChange={(e) => setQType(e.target.value as QuestionType)}>
                  <option value="scenario">Scenario (70%)</option>
                  <option value="definition">Definition / Abbr (30%)</option>
                </select>
              </div>
              <div className="field">
                <label>Complexity</label>
                <select className="select" value={qComplexity} onChange={(e) => setQComplexity(e.target.value as ComplexityLevel)}>
                  <option value="low">Low</option>
                  <option value="medium">Medium</option>
                  <option value="high">High</option>
                </select>
              </div>
              <div className="field">
                <label>Topic</label>
                <input className="input" value={qTopic} onChange={(e) => setQTopic(e.target.value)} required />
              </div>
            </div>
            <div className="field">
              <label>Question Prompt</label>
              <textarea className="textarea" value={qPrompt} onChange={(e) => setQPrompt(e.target.value)} required />
            </div>
            {qOptions.map((opt, idx) => (
              <div className="field" key={idx}>
                <label style={{ display: "flex", justifyContent: "space-between" }}>
                  <span>Option {String.fromCharCode(65 + idx)}</span>
                  <label style={{ display: "flex", alignItems: "center", gap: 5, fontWeight: 500, cursor: "pointer" }}>
                    <input
                      type="radio"
                      name="correctOpt"
                      checked={qCorrect === idx}
                      onChange={() => setQCorrect(idx)}
                    />
                    Correct Answer
                  </label>
                </label>
                <input
                  className="input"
                  value={opt}
                  onChange={(e) => {
                    const copy = [...qOptions];
                    copy[idx] = e.target.value;
                    setQOptions(copy);
                  }}
                  required
                />
              </div>
            ))}
            <div className="field">
              <label>Explanation</label>
              <textarea className="textarea" style={{ minHeight: 75 }} value={qExplanation} onChange={(e) => setQExplanation(e.target.value)} required />
            </div>
          </form>
        </Modal>

        <Modal
          open={!!deleteQTarget}
          title="Delete Question?"
          onClose={() => setDeleteQTarget(null)}
          footer={
            <>
              <button className="btn btn-secondary" onClick={() => setDeleteQTarget(null)}>Cancel</button>
              <button className="btn btn-danger" onClick={confirmRemoveQuestion}>Delete Question</button>
            </>
          }
        >
          <p style={{ marginTop: 0 }}>
            Remove <strong>Rank #{deleteQTarget?.rankOrder}</strong> ({deleteQTarget?.topic}) from this exam?
          </p>
          <p className="muted" style={{ fontSize: 13, marginBottom: 0 }}>
            {deleteQTarget?.prompt}
          </p>
        </Modal>
      </div>
    );
  }

  return (
    <div>
      <div className="page-header">
        <div>
          <h1>Create AI Test</h1>
          <p>Upload TXT, DOCX, or PDF source material to generate, validate, and rank certification-style questions.</p>
        </div>
      </div>

      {error && <div className="alert alert-error">{error}</div>}

      <form onSubmit={handleGenerate} className="grid-2" style={{ alignItems: "start" }}>
        <div className="card">
          <div className="card-header">
            <h3 className="card-title"><FileText size={16} color="#2563eb" /> 1. Source Document</h3>
            {sourceText && (
              <span className="badge badge-green">
                {sourceText.trim().split(/\s+/).length.toLocaleString()} words ready
              </span>
            )}
          </div>

          <input
            ref={fileInputRef}
            type="file"
            accept=".txt,.md,.csv,.docx,.pdf"
            style={{ display: "none" }}
            onChange={(e) => {
              const f = e.target.files?.[0];
              if (f) handleFile(f);
            }}
          />

          <div
            className={`dropzone ${dragActive ? "drag" : ""}`}
            onClick={() => fileInputRef.current?.click()}
            onDragOver={(e) => {
              e.preventDefault();
              setDragActive(true);
            }}
            onDragLeave={() => setDragActive(false)}
            onDrop={(e) => {
              e.preventDefault();
              setDragActive(false);
              const f = e.dataTransfer.files?.[0];
              if (f) handleFile(f);
            }}
          >
            <Upload size={26} color="#2563eb" style={{ marginBottom: 8 }} />
            <div style={{ fontWeight: 600, marginBottom: 4 }}>
              {extracting ? "Extracting document text..." : "Click to upload or drag & drop"}
            </div>
            <div className="muted" style={{ fontSize: 12.5 }}>
              Supports <strong>.PDF</strong>, <strong>.DOCX</strong>, <strong>.TXT</strong>, and <strong>.MD</strong>
            </div>
            {sourceFilename !== "pasted-notes.txt" && (
              <div style={{ marginTop: 10 }}>
                <span className="badge badge-blue">{sourceFilename}</span>
              </div>
            )}
          </div>

          <div className="field" style={{ marginTop: 14 }}>
            <label>Or paste / review extracted text</label>
            <textarea
              className="textarea"
              style={{ minHeight: 220 }}
              value={sourceText}
              onChange={(e) => setSourceText(e.target.value)}
              placeholder="Paste study guide content, AWS whitepaper excerpts, Pearson exam objectives, acronyms (e.g. RPO, RTO, CIDR, IAM, VPC), and definitions here..."
            />
          </div>
        </div>

        <div className="card">
          <div className="card-header">
            <h3 className="card-title"><Sparkles size={16} color="#7c3aed" /> 2. Exam Blueprint &amp; Settings</h3>
          </div>

          <div className="field">
            <label>Test Title</label>
            <input
              className="input"
              value={title}
              onChange={(e) => setTitle(e.target.value)}
              placeholder="e.g. AWS SAA-C03 Networking & Security Mock"
              required
            />
          </div>

          <div className="field">
            <label>Description (optional)</label>
            <input
              className="input"
              value={description}
              onChange={(e) => setDescription(e.target.value)}
              placeholder="Brief overview for candidates"
            />
          </div>

          <div className="form-row">
            <div className="field">
              <label>Exam Style</label>
              <select className="select" value={examStyle} onChange={(e) => setExamStyle(e.target.value)}>
                <option value="AWS Certification">AWS Certification</option>
                <option value="Pearson VUE">Pearson VUE</option>
                <option value="Azure / Cloud">Azure / Cloud</option>
                <option value="Security / CompTIA">Security / CompTIA</option>
                <option value="Custom">Custom Assessment</option>
              </select>
            </div>
            <div className="field">
              <label>Complexity</label>
              <select
                className="select"
                value={complexity}
                onChange={(e) => setComplexity(e.target.value as TestComplexity)}
              >
                <option value="low">Low (Foundational)</option>
                <option value="medium">Medium (Associate)</option>
                <option value="high">High (Professional)</option>
                <option value="mixed">Mixed (Balanced)</option>
              </select>
            </div>
          </div>

          <div className="field">
            <label>Question Count</label>
            <div className="seg-group" style={{ width: "100%" }}>
              {[10, 30, 50].map((n) => (
                <button
                  type="button"
                  key={n}
                  className={`seg-btn ${questionCount === n ? "active" : ""}`}
                  style={{ flex: 1 }}
                  onClick={() => {
                    setQuestionCount(n);
                    setTimeLimitMinutes(n * 2);
                  }}
                >
                  {n} Questions
                </button>
              ))}
            </div>
          </div>

          <div style={{ padding: 14, borderRadius: 10, background: "var(--surface-alt)", border: "1px solid var(--border)", marginBottom: 14 }}>
            <div className="flex-between" style={{ fontSize: 12.5, fontWeight: 600 }}>
              <span>Automatic 70 / 30 Split</span>
              <span>{questionCount} Total</span>
            </div>
            <div className="ratio-bar">
              <div className="ratio-scenario" style={{ width: "70%" }} />
              <div className="ratio-definition" style={{ width: "30%" }} />
            </div>
            <div className="flex-between" style={{ fontSize: 12 }}>
              <span style={{ color: "var(--primary)", fontWeight: 600 }}>{scenarioTarget} Scenario-Based (70%)</span>
              <span style={{ color: "var(--purple)", fontWeight: 600 }}>{defTarget} Definitions &amp; Abbr (30%)</span>
            </div>
          </div>

          <div className="form-row">
            <div className="field">
              <label>Time Limit (minutes)</label>
              <input
                className="input"
                type="number"
                min={5}
                max={240}
                value={timeLimitMinutes}
                onChange={(e) => setTimeLimitMinutes(Number(e.target.value) || 20)}
              />
            </div>
            <div className="field">
              <label>Passing Score (%)</label>
              <input
                className="input"
                type="number"
                min={40}
                max={100}
                value={passingScore}
                onChange={(e) => setPassingScore(Number(e.target.value) || 70)}
              />
            </div>
          </div>

          <button
            type="submit"
            className="btn btn-primary btn-lg"
            style={{ width: "100%", marginTop: 6 }}
            disabled={generating || extracting}
          >
            {generating ? <span className="spinner" /> : <Sparkles size={17} />}
            {generating ? "Generating, Validating & Ranking..." : "Generate, Validate & Rank Test"}
          </button>
        </div>
      </form>
    </div>
  );
};
