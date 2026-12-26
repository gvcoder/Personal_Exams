import React, { useState } from "react";
import { KeyRound, LogOut, ShieldAlert } from "lucide-react";
import { api } from "../api";
import type { User } from "../types";

interface Props {
  user: User;
  onChanged: (updatedUser: User) => void;
  onLogout: () => void;
}

export const ForcePasswordChangeModal: React.FC<Props> = ({
  user,
  onChanged,
  onLogout,
}) => {
  const [currentPassword, setCurrentPassword] = useState("");
  const [newPassword, setNewPassword] = useState("");
  const [confirmPassword, setConfirmPassword] = useState("");
  const [error, setError] = useState<string | null>(null);
  const [saving, setSaving] = useState(false);

  const handleSubmit = async (e: React.FormEvent) => {
    e.preventDefault();
    setError(null);
    if (newPassword.length < 8) {
      setError("New password must be at least 8 characters.");
      return;
    }
    if (newPassword !== confirmPassword) {
      setError("New password and confirmation do not match.");
      return;
    }
    if (newPassword === currentPassword) {
      setError("New password must be different from your current password.");
      return;
    }
    setSaving(true);
    try {
      const updated = await api.changeOwnPassword(currentPassword, newPassword);
      onChanged(updated);
    } catch (err) {
      setError(String(err));
    } finally {
      setSaving(false);
    }
  };

  return (
    <div className="login-shell" style={{ gridTemplateColumns: "1fr", placeItems: "center" }}>
      <div className="login-card" style={{ maxWidth: 460 }}>
        <div className="flex-row" style={{ marginBottom: 10 }}>
          <div className="avatar" style={{ background: "var(--warning)" }}>
            <ShieldAlert size={18} />
          </div>
          <div>
            <h2 style={{ margin: 0, fontSize: 19 }}>Change Default Password</h2>
            <div className="muted" style={{ fontSize: 12.5 }}>
              Signed in as <strong>@{user.username}</strong>
            </div>
          </div>
        </div>

        <p className="subtitle" style={{ marginBottom: 16 }}>
          For lab security, you must replace the default password before accessing ExamForge.
          Choose a strong password of at least 8 characters.
        </p>

        {error && <div className="alert alert-error">{error}</div>}

        <form onSubmit={handleSubmit}>
          <div className="field">
            <label htmlFor="cp-current">Current Password</label>
            <input
              id="cp-current"
              className="input"
              type="password"
              value={currentPassword}
              onChange={(e) => setCurrentPassword(e.target.value)}
              placeholder="Enter current password"
              autoFocus
              required
            />
          </div>
          <div className="field">
            <label htmlFor="cp-new">New Password</label>
            <input
              id="cp-new"
              className="input"
              type="password"
              value={newPassword}
              onChange={(e) => setNewPassword(e.target.value)}
              placeholder="At least 8 characters"
              minLength={8}
              required
            />
          </div>
          <div className="field">
            <label htmlFor="cp-confirm">Confirm New Password</label>
            <input
              id="cp-confirm"
              className="input"
              type="password"
              value={confirmPassword}
              onChange={(e) => setConfirmPassword(e.target.value)}
              placeholder="Re-enter new password"
              minLength={8}
              required
            />
          </div>

          <div className="flex-between" style={{ marginTop: 18 }}>
            <button type="button" className="btn btn-secondary" onClick={onLogout}>
              <LogOut size={15} /> Sign Out
            </button>
            <button type="submit" className="btn btn-primary" disabled={saving}>
              <KeyRound size={15} /> {saving ? "Updating..." : "Update Password"}
            </button>
          </div>
        </form>
      </div>
    </div>
  );
};
