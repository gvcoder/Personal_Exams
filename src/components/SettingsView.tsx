import React, { useEffect, useState } from "react";
import { Save, Database, Sparkles, HardDriveDownload, RotateCcw, Wifi, CheckCircle2, AlertTriangle } from "lucide-react";
import { api, formatBytes, formatDate } from "../api";
import type { AppSettings, BackupInfo, TestConnectionResult } from "../types";
import { Modal } from "./ConfirmDialog";

interface Props {
  onToast: (msg: string) => void;
}

export const SettingsView: React.FC<Props> = ({ onToast }) => {
  const [settings, setSettings] = useState<AppSettings | null>(null);
  const [backups, setBackups] = useState<BackupInfo[]>([]);
  const [backingUp, setBackingUp] = useState(false);
  const [restoreTarget, setRestoreTarget] = useState<BackupInfo | null>(null);
  const [restoring, setRestoring] = useState(false);
  const [testingConn, setTestingConn] = useState(false);
  const [connResult, setConnResult] = useState<TestConnectionResult | null>(null);
  const [saving, setSaving] = useState(false);
  const [error, setError] = useState<string | null>(null);

  const handleTestConnection = async () => {
    if (!settings) return;
    setTestingConn(true);
    setConnResult(null);
    setError(null);
    try {
      const res = await api.testAiConnection(settings);
      setConnResult(res);
    } catch (err) {
      setError(String(err));
    } finally {
      setTestingConn(false);
    }
  };

  const loadBackups = async () => {
    try {
      const list = await api.listDbBackups();
      setBackups(list);
    } catch {
      // ignore initial list failure
    }
  };

  useEffect(() => {
    api.getSettings().then(setSettings).catch((e) => setError(String(e)));
    void loadBackups();
  }, []);

  const handleBackup = async () => {
    setBackingUp(true);
    setError(null);
    try {
      const bk = await api.createDbBackup();
      onToast(`Backup created: ${bk.fileName}`);
      await loadBackups();
    } catch (err) {
      setError(String(err));
    } finally {
      setBackingUp(false);
    }
  };

  const handleRestore = async () => {
    if (!restoreTarget) return;
    setRestoring(true);
    setError(null);
    try {
      const safety = await api.restoreDbBackup(restoreTarget.fileName);
      onToast(`Restored ${restoreTarget.fileName} (safety backup: ${safety.fileName}).`);
      setRestoreTarget(null);
      await loadBackups();
      const refreshed = await api.getSettings();
      setSettings(refreshed);
    } catch (err) {
      setError(String(err));
    } finally {
      setRestoring(false);
    }
  };

  const handleSave = async (e: React.FormEvent) => {
    e.preventDefault();
    if (!settings) return;
    setSaving(true);
    setError(null);
    try {
      const saved = await api.saveSettings(settings);
      setSettings(saved);
      onToast("Settings saved to local SQLite database.");
    } catch (err) {
      setError(String(err));
    } finally {
      setSaving(false);
    }
  };

  if (!settings) return <div className="empty-state">Loading settings...</div>;

  return (
    <div>
      <div className="page-header">
        <div>
          <h1>AI &amp; Database Settings</h1>
          <p>Configure your question generation engine and inspect local SQLite storage.</p>
        </div>
      </div>

      {error && <div className="alert alert-error">{error}</div>}

      <div className="grid-2" style={{ alignItems: "start" }}>
        <form className="card" onSubmit={handleSave}>
          <div className="card-header">
            <h3 className="card-title"><Sparkles size={16} color="#7c3aed" /> AI Generation Engine</h3>
          </div>

          <div className="field">
            <label>Provider</label>
            <select
              className="select"
              value={settings.aiProvider}
              onChange={(e) => setSettings({ ...settings, aiProvider: e.target.value as AppSettings["aiProvider"] })}
            >
              <option value="local">Local Exam Synthesizer (Offline, Zero API Key)</option>
              <option value="openai">OpenAI-Compatible API (OpenAI / Ollama / LM Studio)</option>
              <option value="gemini">Google Gemini API</option>
            </select>
          </div>

          {settings.aiProvider !== "local" && (
            <>
              {settings.aiProvider === "openai" && (
                <div className="field">
                  <label>API Base URL</label>
                  <input
                    className="input"
                    value={settings.apiBaseUrl}
                    onChange={(e) => setSettings({ ...settings, apiBaseUrl: e.target.value })}
                    placeholder="https://api.openai.com/v1 or http://localhost:11434/v1"
                  />
                </div>
              )}
              <div className="field">
                <label>Model Name</label>
                <input
                  className="input"
                  value={settings.modelName}
                  onChange={(e) => setSettings({ ...settings, modelName: e.target.value })}
                  placeholder={settings.aiProvider === "gemini" ? "gemini-2.0-flash" : "gpt-4o-mini"}
                />
              </div>
              <div className="field">
                <label>API Key (stored in OS Keyring, never in SQLite)</label>
                <input
                  className="input"
                  type="password"
                  value={settings.apiKey}
                  onChange={(e) => setSettings({ ...settings, apiKey: e.target.value })}
                  placeholder="sk-..."
                />
              </div>
            </>
          )}

          <div className="field">
            <label>Default Passing Score (%)</label>
            <input
              className="input"
              type="number"
              min={40}
              max={100}
              value={settings.defaultPassingScore}
              onChange={(e) => setSettings({ ...settings, defaultPassingScore: Number(e.target.value) || 70 })}
            />
          </div>

          {connResult && (
            <div className={`alert ${connResult.ok ? "alert-success" : "alert-error"}`}>
              {connResult.ok ? <CheckCircle2 size={16} /> : <AlertTriangle size={16} />}
              <div>
                <strong>{connResult.ok ? "Connection OK" : "Connection Failed"}</strong> ({connResult.latencyMs}ms): {connResult.message}
              </div>
            </div>
          )}

          <div className="flex-row">
            <button type="submit" className="btn btn-primary" disabled={saving}>
              <Save size={15} /> {saving ? "Saving..." : "Save Configuration"}
            </button>
            <button
              type="button"
              className="btn btn-secondary"
              onClick={handleTestConnection}
              disabled={testingConn}
            >
              <Wifi size={15} /> {testingConn ? "Testing..." : "Test Connection"}
            </button>
          </div>
        </form>

        <div className="card">
          <div className="card-header">
            <h3 className="card-title"><Database size={16} color="#2563eb" /> Local SQLite Storage</h3>
            <span className="badge badge-green">Connected</span>
          </div>
          <p className="muted" style={{ marginTop: 0, fontSize: 13 }}>
            All users, password hashes, generated tests, ranked questions, and historical attempt records live inside a single local SQLite file on this machine.
          </p>
          <div style={{ padding: 12, borderRadius: 8, background: "var(--surface-alt)", border: "1px solid var(--border)" }}>
            <div style={{ fontSize: 11.5, fontWeight: 600, color: "#64748b", marginBottom: 4 }}>DATABASE PATH</div>
            <div className="mono" style={{ wordBreak: "break-all" }}>{settings.dbPath}</div>
          </div>
          <div className="alert alert-info" style={{ marginTop: 14, marginBottom: 0 }}>
            If an external AI API fails or no key is set, ExamForge gracefully falls back to the built-in offline synthesizer and still runs the full Validation &amp; Ranking pipeline.
          </div>
        </div>
      </div>

      <div className="card" style={{ marginTop: 20 }}>
        <div className="card-header">
          <h3 className="card-title"><HardDriveDownload size={16} color="#059669" /> Database Backup &amp; Restore</h3>
          <button
            type="button"
            className="btn btn-primary btn-sm"
            onClick={handleBackup}
            disabled={backingUp}
          >
            <HardDriveDownload size={14} /> {backingUp ? "Creating..." : "Create Backup"}
          </button>
        </div>
        <p className="muted" style={{ marginTop: 0, fontSize: 13 }}>
          Uses SQLite online <code>VACUUM INTO</code> for consistent snapshots without stopping the app. Restoring automatically saves a <code>pre_restore</code> safety backup first.
        </p>

        {backups.length === 0 ? (
          <div className="empty-state" style={{ padding: "22px 16px" }}>
            No backups created yet. Click <strong>Create Backup</strong> to save a snapshot.
          </div>
        ) : (
          <div className="table-wrap">
            <table>
              <thead>
                <tr>
                  <th>Backup File</th>
                  <th>Size</th>
                  <th>Created</th>
                  <th style={{ textAlign: "right" }}>Action</th>
                </tr>
              </thead>
              <tbody>
                {backups.map((b) => (
                  <tr key={b.fileName}>
                    <td className="mono">{b.fileName}</td>
                    <td>{formatBytes(b.sizeBytes)}</td>
                    <td className="muted">{formatDate(b.createdAt)}</td>
                    <td style={{ textAlign: "right" }}>
                      <button
                        type="button"
                        className="btn btn-secondary btn-sm"
                        onClick={() => setRestoreTarget(b)}
                      >
                        <RotateCcw size={13} /> Restore
                      </button>
                    </td>
                  </tr>
                ))}
              </tbody>
            </table>
          </div>
        )}
      </div>

      <Modal
        open={!!restoreTarget}
        title="Restore Database Backup?"
        onClose={() => setRestoreTarget(null)}
        footer={
          <>
            <button className="btn btn-secondary" onClick={() => setRestoreTarget(null)}>Cancel</button>
            <button className="btn btn-danger" onClick={handleRestore} disabled={restoring}>
              {restoring ? "Restoring..." : "Restore Backup"}
            </button>
          </>
        }
      >
        <p style={{ marginTop: 0 }}>
          Restore live data from <strong className="mono">{restoreTarget?.fileName}</strong>?
        </p>
        <div className="alert alert-info" style={{ marginBottom: 0 }}>
          A <strong>pre_restore</strong> safety backup of your current database will be created automatically before overwriting.
        </div>
      </Modal>
    </div>
  );
};
