import React, { useEffect, useState } from "react";
import { UserPlus, Edit3, Trash2, Shield, User as UserIcon, Search } from "lucide-react";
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
  const [deleteTarget, setDeleteTarget] = useState<User | null>(null);
  const [searchQuery, setSearchQuery] = useState("");
  const [roleFilter, setRoleFilter] = useState<"all" | "admin" | "user">("all");
  const [statusFilter, setStatusFilter] = useState<"all" | "active" | "inactive">("all");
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

  const confirmDelete = async () => {
    if (!deleteTarget) return;
    if (deleteTarget.id === currentUser.id) {
      onToast("You cannot delete your own active admin account.");
      setDeleteTarget(null);
      return;
    }
    try {
      await api.deleteUser(deleteTarget.id);
      onToast(`Deleted user "${deleteTarget.username}".`);
      setDeleteTarget(null);
      await load();
    } catch (err) {
      setError(String(err));
      setDeleteTarget(null);
    }
  };

  const filteredUsers = users.filter((u) => {
    const q = searchQuery.trim().toLowerCase();
    const matchesSearch =
      !q ||
      u.fullName.toLowerCase().includes(q) ||
      u.username.toLowerCase().includes(q) ||
      u.email.toLowerCase().includes(q);
    const matchesRole = roleFilter === "all" || u.role === roleFilter;
    const matchesStatus =
      statusFilter === "all" ||
      (statusFilter === "active" ? u.isActive : !u.isActive);
    return matchesSearch && matchesRole && matchesStatus;
  });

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
        <div className="flex-between" style={{ marginBottom: 14, flexWrap: "wrap", gap: 10 }}>
          <div style={{ position: "relative", minWidth: 240, flex: "1 1 240px", maxWidth: 340 }}>
            <Search size={14} style={{ position: "absolute", left: 10, top: "50%", transform: "translateY(-50%)", color: "var(--text-muted)" }} />
            <input
              className="input"
              style={{ paddingLeft: 32 }}
              value={searchQuery}
              onChange={(e) => setSearchQuery(e.target.value)}
              placeholder="Search name, username, or email..."
            />
          </div>
          <div className="flex-row">
            <select className="select" style={{ width: 130 }} value={roleFilter} onChange={(e) => setRoleFilter(e.target.value as "all" | "admin" | "user")}>
              <option value="all">All Roles</option>
              <option value="admin">Admin</option>
              <option value="user">Candidate</option>
            </select>
            <select className="select" style={{ width: 130 }} value={statusFilter} onChange={(e) => setStatusFilter(e.target.value as "all" | "active" | "inactive")}>
              <option value="all">All Status</option>
              <option value="active">Active</option>
              <option value="inactive">Inactive</option>
            </select>
          </div>
        </div>
        {loading ? (
          <div className="empty-state">Loading users...</div>
        ) : filteredUsers.length === 0 ? (
          <div className="empty-state">No users match the current filter.</div>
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
                {filteredUsers.map((u) => (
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
                          onClick={() => setDeleteTarget(u)}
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

      <Modal
        open={!!deleteTarget}
        title="Delete User Account?"
        onClose={() => setDeleteTarget(null)}
        footer={
          <>
            <button className="btn btn-secondary" onClick={() => setDeleteTarget(null)}>Cancel</button>
            <button className="btn btn-danger" onClick={confirmDelete}>Delete User</button>
          </>
        }
      >
        <p style={{ marginTop: 0 }}>
          Permanently delete <strong>{deleteTarget?.fullName}</strong> (<code>@{deleteTarget?.username}</code>)?
        </p>
        <div className="alert alert-info" style={{ marginBottom: 0 }}>
          This will also remove their saved exam history and revoke any active sessions.
        </div>
      </Modal>
    </div>
  );
};
