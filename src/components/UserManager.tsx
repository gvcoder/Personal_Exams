import React, { useEffect, useState } from "react";
import { UserPlus, Edit3, Trash2, Shield, User as UserIcon } from "lucide-react";
import { api, formatDate } from "../api";
import type { User, UserRole } from "../types";
import { Modal } from "./ConfirmDialog";

interface Props {
  currentUser: User;
  onToast: (msg: string) => void;
}

export const UserManager: React.FC<Props> = ({ currentUser, onToast }) => {
  const [users, setUsers] = useState<User[]>([]);
  const [loading, setLoading] = useState(true);
  const [modalOpen, setModalOpen] = useState(false);
  const [editing, setEditing] = useState<User | null>(null);
  const [error, setError] = useState<string | null>(null);

  const [username, setUsername] = useState("");
  const [fullName, setFullName] = useState("");
  const [email, setEmail] = useState("");
  const [role, setRole] = useState<UserRole>("user");
  const [password, setPassword] = useState("");
  const [isActive, setIsActive] = useState(true);
  const [saving, setSaving] = useState(false);

  const load = async () => {
    setLoading(true);
    try {
      const list = await api.listUsers();
      setUsers(list);
    } catch (e) {
      setError(String(e));
    } finally {
      setLoading(false);
    }
  };

  useEffect(() => {
    load();
  }, []);

  const openCreate = () => {
    setEditing(null);
    setUsername("");
    setFullName("");
    setEmail("");
    setRole("user");
    setPassword("");
    setIsActive(true);
    setError(null);
    setModalOpen(true);
  };

  const openEdit = (u: User) => {
    setEditing(u);
    setUsername(u.username);
    setFullName(u.fullName);
    setEmail(u.email);
    setRole(u.role);
    setPassword("");
    setIsActive(u.isActive);
    setError(null);
    setModalOpen(true);
  };

  const handleSave = async (e: React.FormEvent) => {
    e.preventDefault();
    setError(null);
    setSaving(true);
    try {
      if (editing) {
        await api.updateUser({
          id: editing.id,
          fullName,
          email,
          role,
          isActive,
          newPassword: password.trim() ? password : null,
        });
        onToast(`Updated user "${editing.username}".`);
      } else {
        await api.createUser({ username, fullName, email, role, password });
        onToast(`Created user "${username}".`);
      }
      setModalOpen(false);
      await load();
    } catch (err) {
      setError(String(err));
    } finally {
      setSaving(false);
    }
  };

  const handleDelete = async (u: User) => {
    if (u.id === currentUser.id) {
      onToast("You cannot delete your own active admin account.");
      return;
    }
    try {
      await api.deleteUser(u.id);
      onToast(`Deleted user "${u.username}".`);
      await load();
    } catch (err) {
      setError(String(err));
    }
  };

  return (
    <div>
      <div className="page-header">
        <div>
          <h1>User Management</h1>
          <p>Create, edit, deactivate, and manage administrator and candidate accounts.</p>
        </div>
        <button className="btn btn-primary" onClick={openCreate}>
          <UserPlus size={16} />
          Add User
        </button>
      </div>

      {error && !modalOpen && <div className="alert alert-error">{error}</div>}

      <div className="card">
        {loading ? (
          <div className="empty-state">Loading users...</div>
        ) : (
          <div className="table-wrap">
            <table>
              <thead>
                <tr>
                  <th>User</th>
                  <th>Email</th>
                  <th>Role</th>
                  <th>Status</th>
                  <th>Created</th>
                  <th style={{ textAlign: "right" }}>Actions</th>
                </tr>
              </thead>
              <tbody>
                {users.map((u) => (
                  <tr key={u.id}>
                    <td>
                      <div className="flex-row">
                        <div className="avatar" style={{ background: u.role === "admin" ? "#1e293b" : "#2563eb" }}>
                          {u.fullName.slice(0, 2).toUpperCase()}
                        </div>
                        <div>
                          <strong>{u.fullName}</strong>
                          <div className="muted" style={{ fontSize: 12 }}>@{u.username}</div>
                        </div>
                      </div>
                    </td>
                    <td className="muted">{u.email || "—"}</td>
                    <td>
                      <span className={`badge ${u.role === "admin" ? "badge-purple" : "badge-blue"}`}>
                        {u.role === "admin" ? <Shield size={11} /> : <UserIcon size={11} />}
                        {u.role === "admin" ? "Admin" : "Candidate"}
                      </span>
                    </td>
                    <td>
                      <span className={`badge ${u.isActive ? "badge-green" : "badge-slate"}`}>
                        {u.isActive ? "Active" : "Inactive"}
                      </span>
                    </td>
                    <td className="muted">{formatDate(u.createdAt)}</td>
                    <td style={{ textAlign: "right" }}>
                      <div className="flex-row" style={{ justifyContent: "flex-end" }}>
                        <button className="btn btn-secondary btn-sm" onClick={() => openEdit(u)}>
                          <Edit3 size={13} /> Edit
                        </button>
                        <button
                          className="btn btn-danger btn-sm"
                          onClick={() => handleDelete(u)}
                          disabled={u.id === currentUser.id}
                          title={u.id === currentUser.id ? "Cannot delete yourself" : "Delete user"}
                        >
                          <Trash2 size={13} />
                        </button>
                      </div>
                    </td>
                  </tr>
                ))}
              </tbody>
            </table>
          </div>
        )}
      </div>

      <Modal
        open={modalOpen}
        title={editing ? `Edit User — @${editing.username}` : "Create New User"}
        onClose={() => setModalOpen(false)}
        footer={
          <>
            <button className="btn btn-secondary" onClick={() => setModalOpen(false)}>Cancel</button>
            <button className="btn btn-primary" form="user-form" type="submit" disabled={saving}>
              {saving ? "Saving..." : editing ? "Save Changes" : "Create User"}
            </button>
          </>
        }
      >
        {error && <div className="alert alert-error">{error}</div>}
        <form id="user-form" onSubmit={handleSave}>
          {!editing && (
            <div className="field">
              <label>Username</label>
              <input
                className="input"
                value={username}
                onChange={(e) => setUsername(e.target.value)}
                placeholder="jdoe"
                required
                minLength={3}
              />
            </div>
          )}
          <div className="form-row">
            <div className="field">
              <label>Full Name</label>
              <input
                className="input"
                value={fullName}
                onChange={(e) => setFullName(e.target.value)}
                placeholder="Jordan Doe"
                required
              />
            </div>
            <div className="field">
              <label>Email</label>
              <input
                className="input"
                type="email"
                value={email}
                onChange={(e) => setEmail(e.target.value)}
                placeholder="jordan@company.local"
              />
            </div>
          </div>
          <div className="form-row">
            <div className="field">
              <label>Role</label>
              <select className="select" value={role} onChange={(e) => setRole(e.target.value as UserRole)}>
                <option value="user">Candidate (Take Tests)</option>
                <option value="admin">Administrator (Full Access)</option>
              </select>
            </div>
            <div className="field">
              <label>{editing ? "Reset Password (Optional)" : "Password"}</label>
              <input
                className="input"
                type="password"
                value={password}
                onChange={(e) => setPassword(e.target.value)}
                placeholder={editing ? "Leave blank to keep current" : "Min 4 characters"}
                required={!editing}
              />
            </div>
          </div>
          {editing && (
            <label style={{ display: "flex", alignItems: "center", gap: 8, marginTop: 6, cursor: "pointer" }}>
              <input
                type="checkbox"
                checked={isActive}
                onChange={(e) => setIsActive(e.target.checked)}
              />
              <span>Account is active and allowed to log in</span>
            </label>
          )}
        </form>
      </Modal>
    </div>
  );
};
