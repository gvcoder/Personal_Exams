# ExamForge Desktop — QA Test Plan, Scenarios, Test Cases & Test Data

Welcome to **ExamForge Desktop** beta testing! This guide is designed for first-time testers and QA freshers to verify every feature end-to-end across **Windows**, **macOS**, and **Linux** desktop builds.

---

## 1. Test Plan

### 1.1 Purpose & Objectives
- Verify that ExamForge installs, launches, and operates purely as a **local desktop application** (no hosting or cloud database required).
- Validate **role-based access** for **Administrators** and **Candidates**.
- Confirm **document extraction** (`.txt`, `.md`, `.csv`, `.docx`, `.pdf`), **AI question generation**, the **70% scenario / 30% definition & abbreviation** blueprint, and **validation & ranking**.
- Verify **exam taking**, **timer & keyboard shortcuts**, **SQLite persistence across restarts**, and **Admin Leaderboard** accuracy.

### 1.2 Scope

| In Scope | Out of Scope (v1.0.0) |
| :--- | :--- |
| Installation & launch on Windows (`.msi`/`.exe`), macOS (`.dmg`/`.app`), Linux (`.deb`/`.AppImage`) | Web hosting / browser deployment |
| Local login, logout, role separation, password hashing behavior | Multi-machine real-time database sync |
| Admin Dashboard KPIs & quick actions | SSO / OAuth / LDAP authentication |
| User CRUD (create, edit, deactivate, reset password, delete) | Automated email invitations |
| Upload `.txt`, `.md`, `.csv`, `.docx`, `.pdf` & pasted text | Scanned image-only PDFs (OCR) |
| Test generation (`10` / `30` / `50` Qs, `low`/`medium`/`high`/`mixed`), 70/30 split, validation & ranking | Custom split ratios other than 70/30 |
| Question edit/delete, publish/unpublish, delete test | Exporting tests/results to PDF or CSV |
| Candidate exam runner, timer, flag-for-review, keyboard shortcuts, auto-submit | Webcam/proctoring features |
| Results review, attempt history, SQLite persistence across restarts | External cloud telemetry |
| Admin Leaderboard filtering & user history drill-down | Mobile (iOS/Android) builds |
| AI provider settings (`local`, `openai`, `gemini`) & fallback behavior | Paying for external API quotas during beta |

### 1.3 Target Test Environments
Each tester should test on at least one of the following:
- **Windows**: Windows 10/11 (`.msi` or NSIS `.exe` installer)
- **macOS**: macOS 13+ Intel or Apple Silicon (universal `.dmg`)
- **Linux**: Ubuntu 22.04+ (`.deb` or `.AppImage`)

### 1.4 Prerequisites (Before You Start)
1. Download the `v1.0.0` installer for your OS from the GitHub Releases page and install it.
2. Launch **ExamForge** and confirm the Login screen appears without errors.
3. Prepare the sample test files from **Section 4.3** (`.txt`, `.docx`, `.pdf`, and an unsupported file like `.jpg`).
4. Optional: If testing external AI providers, have a valid OpenAI / Gemini API key or a running local **Ollama** server (`http://localhost:11434/v1`).

### 1.5 Entry & Exit Criteria
- **Entry Criteria**: Release `v1.0.0` installer builds successfully; app opens to Login screen with seeded accounts present.
- **Exit Criteria (Beta Sign-off)**:
  - **100%** of **P1 (Critical)** test cases executed and passed.
  - **≥ 90%** of **P2 (High)** test cases passed.
  - **0** open **S1 (Blocker)** or **S2 (Critical)** defects.
  - Data persistence verified after closing and reopening the app.

### 1.6 Defect Severity Rubric

| Severity | Definition | Example |
| :--- | :--- | :--- |
| **S1 — Blocker** | App crashes, fails to launch, or data is lost | App crashes on startup or SQLite file corrupts |
| **S2 — Critical** | Core feature completely broken with no workaround | Cannot generate a test, submit an exam, or log in |
| **S3 — Major** | Feature works partially or gives wrong calculation | 70/30 split is wrong, leaderboard score miscalculated |
| **S4 — Minor** | Small UI glitch, typo, or cosmetic issue | Text slightly clipped, button misalignment |

### 1.7 Bug Report Template
Copy this template when reporting an issue on GitHub:

```markdown
### Summary
[Short title describing the bug]

- **Test Case ID**: TC-___
- **OS & Version**: (e.g., Windows 11 / macOS 14.5 / Ubuntu 22.04)
- **App Version**: v1.0.0
- **Severity**: S1 / S2 / S3 / S4
- **Role**: Admin / Candidate

### Steps to Reproduce
1. ...
2. ...

### Expected Result
...

### Actual Result
...

### Screenshot / Error Message
(Attach screenshot or paste exact error banner text)
```

---

## 2. Test Scenarios

| Scenario ID | Module | Role | What We Are Testing |
| :--- | :--- | :--- | :--- |
| **TS-01** | Installation & First Launch | All | Clean install, window rendering, seeded SQLite DB creation |
| **TS-02** | Authentication & RBAC | All | Valid/invalid login, quick-fill buttons, inactive user lock, Admin vs Candidate menus |
| **TS-03** | Admin Dashboard | Admin | KPI cards reflect real SQLite counts, quick actions navigate correctly, recent attempts review |
| **TS-04** | User Management | Admin | Create, duplicate check, edit, password reset, deactivate, delete & self-delete/last-admin guards |
| **TS-05** | Document Parsing | Admin | Extract text from `.txt`, `.md`, `.docx`, `.pdf`, drag-and-drop, unsupported/short file errors |
| **TS-06** | AI Test Generation | Admin | Generate 10/30/50 Qs across low/medium/high/mixed complexity with exact 70/30 split |
| **TS-07** | Validation & Ranking | Admin | Quality scores (`0–100`), status badges (`valid`/`warning`/`flagged`), rank ordering, edit/delete question |
| **TS-08** | Exam Catalog & Publishing | Admin / User | Draft vs Published visibility, publish/unpublish toggle, delete test, candidate best-score badge |
| **TS-09** | Exam Runner | Candidate | Start exam, select options, timer countdown & low-time alert, flag-for-review, keyboard shortcuts, submit modal, auto-submit |
| **TS-10** | Results Review & History | Candidate / Admin | Pass/fail calculation, Scenario vs Def/Abbr breakdown, filters, answer explanations, saved history |
| **TS-11** | Admin Leaderboard | Admin | Global & per-exam ranking, Scenario/Def accuracy, avg duration, user history drill-down |
| **TS-12** | AI & Database Settings | Admin | Save settings, DB path display, offline local synthesizer, external API fallback |
| **TS-13** | Data Persistence | All | Close and reopen the desktop app — users, exams, attempts, and settings remain intact |

---

## 3. Manual Test Cases

Mark each case as **Pass**, **Fail**, or **Blocked** as you execute it.

### 3.1 Installation & Authentication (`TS-01`, `TS-02`)

| ID | Title | Priority | Preconditions | Steps & Test Data | Expected Result | Status |
| :--- | :--- | :---: | :--- | :--- | :--- | :---: |
| **TC-001** | Fresh install & launch | P1 | Fresh machine (no prior DB) | 1. Install ExamForge `v1.0.0`.<br>2. Launch app. | Login screen renders cleanly (no blank screen/crash). Window title shows `ExamForge — AI Certification Exam Studio`. | `[ ]` |
| **TC-002** | Admin login (valid) | P1 | On Login screen | 1. Enter `admin` / `admin123`.<br>2. Click **Sign In**. | Logs in as **System Administrator** (`ADMIN`). Lands on **Admin Dashboard** with full admin sidebar. | `[ ]` |
| **TC-003** | Candidate login (quick-fill) | P1 | On Login screen | 1. Click seeded **alice** quick-fill button.<br>2. Click **Sign In**. | Credentials populate (`alice` / `pass123`). Logs in as **Alice Chen** (`USER`). Lands on **Available Exams**. | `[ ]` |
| **TC-004** | Role-based sidebar separation | P1 | Logged in as `alice` | 1. Inspect left sidebar. | Only **Available Exams**, **My Test History**, and **Sign Out** are visible. Admin menus (`Dashboard`, `Create AI Test`, `Manage Users`, `Leaderboard`, `AI & Database`) are hidden. | `[ ]` |
| **TC-005** | Invalid password error | P2 | On Login screen | 1. Enter `admin` / `wrongpass`.<br>2. Click **Sign In**. | Red error alert displays: `Invalid username or password.` User stays on Login screen. | `[ ]` |
| **TC-006** | Case-insensitive username | P3 | On Login screen | 1. Enter `ADMIN` / `admin123`.<br>2. Click **Sign In**. | Login succeeds normally. | `[ ]` |
| **TC-007** | Sign out flow | P2 | Logged in as any user | 1. Click **Sign Out** in bottom sidebar. | Session clears and app returns to Login screen. | `[ ]` |

### 3.2 Admin Dashboard (`TS-03`)

| ID | Title | Priority | Preconditions | Steps & Test Data | Expected Result | Status |
| :--- | :--- | :---: | :--- | :--- | :--- | :---: |
| **TC-008** | Seeded KPI verification | P2 | Fresh DB, logged in as `admin` | 1. View **Dashboard**. | KPIs show: **3** Registered Users, **1** Test (1 published, 10 questions), **2** attempts, **100%** pass rate (Alice 90%, Marcus 70%). | `[ ]` |
| **TC-009** | Quick Actions & Recent Review | P3 | Logged in as `admin` | 1. Click **Upload TXT / DOCX / PDF & Generate Exam**.<br>2. Go back to Dashboard, click **Review** on Alice's attempt. | Navigates to **Create AI Test**, then opens Alice's **Results Review** (90%, PASS). | `[ ]` |

### 3.3 User Management (`TS-04`)

| ID | Title | Priority | Preconditions | Steps & Test Data | Expected Result | Status |
| :--- | :--- | :---: | :--- | :--- | :--- | :---: |
| **TC-010** | Create candidate user | P1 | Admin → **Manage Users** | 1. Click **Add User**.<br>2. Enter Username `qa_tester1`, Full Name `QA Tester One`, Email `qa1@example.local`, Role `Candidate`, Password `test1234`.<br>3. Click **Create User**. | Toast confirms creation. `qa_tester1` appears in the table with **Candidate** and **Active** badges. | `[ ]` |
| **TC-011** | Reject duplicate username | P2 | `qa_tester1` exists | 1. Click **Add User**.<br>2. Enter Username `QA_TESTER1`, valid name/password.<br>3. Submit. | Error banner shown: `Username 'QA_TESTER1' already exists.` Modal stays open; duplicate not created. | `[ ]` |
| **TC-012** | Reject short username/password | P3 | Admin → **Manage Users** | 1. Try username `ab` or password `12`.<br>2. Submit. | Validation prevents saving (browser `minLength` or error message `Password must be at least 4 characters.`). | `[ ]` |
| **TC-013** | Edit user & reset password | P1 | `qa_tester1` exists | 1. Click **Edit** on `qa_tester1`.<br>2. Change name to `QA Tester Updated` and Reset Password to `newpass1`.<br>3. Save, sign out, login with `qa_tester1` / `test1234`, then `newpass1`. | Old password fails; new password logs in successfully with updated name `QA Tester Updated`. | `[ ]` |
| **TC-014** | Deactivate user blocks login | P1 | Logged in as `admin` | 1. Edit `qa_tester1`, uncheck **Account is active and allowed to log in**, Save.<br>2. Sign out and try logging in as `qa_tester1`. | Error shown: `This account has been deactivated by an administrator.` Re-activate afterward as `admin`. | `[ ]` |
| **TC-015** | Self-delete protection | P2 | Logged in as `admin` | 1. Check the delete (trash) button on the `admin` row. | Delete button is **disabled** for your own active account. | `[ ]` |
| **TC-016** | Delete candidate user | P2 | Create temp user `temp_del` | 1. Click trash icon on `temp_del`. | Toast confirms deletion; user is removed from the list immediately. | `[ ]` |

### 3.4 Document Parsing & AI Test Generation (`TS-05`, `TS-06`)

| ID | Title | Priority | Preconditions | Steps & Test Data | Expected Result | Status |
| :--- | :--- | :---: | :--- | :--- | :--- | :---: |
| **TC-017** | Upload `.txt` file & extract | P1 | Admin → **Create AI Test** | 1. Prepare `cloud_notes.txt` from Section 4.3.<br>2. Click dropzone or drag & drop file. | Toast displays extracted word count. Text area populates. Filename badge shows `cloud_notes.txt`. Title auto-fills if blank. | `[ ]` |
| **TC-018** | Upload `.docx` file & extract | P1 | Admin → **Create AI Test** | 1. Save Section 4.3 text into Word/LibreOffice as `cloud_guide.docx`.<br>2. Upload it. | Text extracts cleanly with paragraphs preserved and no raw XML tags (`<w:t>`). | `[ ]` |
| **TC-019** | Upload `.pdf` file & extract | P1 | Admin → **Create AI Test** | 1. Export Section 4.3 text to PDF as `cloud_guide.pdf`.<br>2. Upload it. | Readable text extracts cleanly with word count badge shown. | `[ ]` |
| **TC-020** | Unsupported file type error | P2 | Admin → **Create AI Test** | 1. Drag & drop an unsupported file (e.g., `photo.png` or `file.exe`). | Red alert displays: `Unsupported file type. Please upload a .txt, .md, .docx, or .pdf file.` | `[ ]` |
| **TC-021** | Too-short text rejection | P2 | Admin → **Create AI Test** | 1. Paste `Too short text.` (< 40 chars).<br>2. Enter title, click **Generate**. | Red error alert displays requesting at least 40 characters of source text. | `[ ]` |
| **TC-022** | Generate 10 Qs (70/30 split) | P1 | Admin → **Create AI Test** | 1. Paste Section 4.3 text.<br>2. Title: `Beta 10Q Medium`, Style: `AWS Certification`, Complexity: `Medium`, Count: `10`.<br>3. Click **Generate, Validate & Rank Test**. | Generates **10** questions: **7 Scenario (70%)** and **3 Definitions & Abbr (30%)**. Test status starts as **Draft**. | `[ ]` |
| **TC-023** | Generate 30 Qs (70/30 split) | P1 | Admin → **Create AI Test** | 1. Repeat with Count: `30`, Complexity: `Mixed`, Style: `Pearson VUE`. | Generates **30** questions: **21 Scenario (70%)** and **9 Definitions & Abbr (30%)**. Time limit defaulted to `60m`. | `[ ]` |
| **TC-024** | Generate 50 Qs (70/30 split) | P1 | Admin → **Create AI Test** | 1. Repeat with Count: `50`, Complexity: `High`. | Generates **50** questions: **35 Scenario (70%)** and **15 Definitions & Abbr (30%)**. Time limit defaulted to `100m`. | `[ ]` |

### 3.5 Validation, Ranking & Publishing (`TS-07`, `TS-08`)

| ID | Title | Priority | Preconditions | Steps & Test Data | Expected Result | Status |
| :--- | :--- | :---: | :--- | :--- | :--- | :---: |
| **TC-025** | Verify ranking & validation cards | P1 | Open `Beta 10Q Medium` | 1. Inspect KPI row and question cards.<br>2. Toggle filter tabs (`All`, `Scenario`, `Definitions & Abbr`). | Questions are numbered `Rank #1` → `#10` in descending `qualityScore` order. Each card shows type badge, complexity, topic, validation status, score, options (correct highlighted green), explanation, and validation checks. | `[ ]` |
| **TC-026** | Edit a generated question | P2 | Viewing `Beta 10Q Medium` | 1. Click **Edit** on Rank #1.<br>2. Change prompt text, switch Correct Answer to Option B, save. | Question updates immediately, shows `valid` status, and new correct option is highlighted green. | `[ ]` |
| **TC-027** | Delete a generated question | P2 | Viewing `Beta 10Q Medium` | 1. Click trash icon on the last question. | Question count updates from `10` to `9` and avg quality score recalculates. | `[ ]` |
| **TC-028** | Draft test hidden from candidates | P1 | `Beta 10Q Medium` is `Draft` | 1. Sign out and log in as `alice`.<br>2. Check **Available Exams**. | `Beta 10Q Medium` is **NOT** visible to `alice`. Only published tests appear. | `[ ]` |
| **TC-029** | Publish test makes it visible | P1 | Log in as `admin` | 1. Go to **Manage Exams**.<br>2. Click **Publish** on `Beta 10Q Medium`.<br>3. Log in as `alice`. | Status badge turns green (`published`). `alice` now sees `Beta 10Q Medium` with **Start Exam**. | `[ ]` |
| **TC-030** | Unpublish & delete test | P2 | Log in as `admin` | 1. In **Manage Exams**, click **Unpublish** on a disposable test.<br>2. Click trash icon to delete it. | Test returns to `draft`, then is permanently removed from the table. | `[ ]` |

### 3.6 Exam Runner, Results & History (`TS-09`, `TS-10`)

| ID | Title | Priority | Preconditions | Steps & Test Data | Expected Result | Status |
| :--- | :--- | :---: | :--- | :--- | :--- | :---: |
| **TC-031** | Start exam & answer with mouse | P1 | Logged in as `qa_tester1` | 1. Open **Available Exams** → **Start Exam** on `AWS SAA-C03 Foundations (Sample)`.<br>2. Click an option on Q1, click **Next**. | Timer starts counting down from `20:00`. Selected option highlights blue. Navigator dot `1` shows answered state. | `[ ]` |
| **TC-032** | Keyboard shortcuts | P2 | Inside active exam | 1. Press `A`, `B`, `C`, or `D`.<br>2. Press `F`.<br>3. Press `→` then `←`. | Option selects via key, `F` toggles yellow Flag dot on navigator, arrow keys move forward/backward. | `[ ]` |
| **TC-033** | Submit confirmation dialog | P1 | Inside active exam (2 unanswered) | 1. Click **Finish & Submit Exam**. | Modal shows exact answered count, flagged count, and info banner noting unanswered items will be marked incorrect. | `[ ]` |
| **TC-034** | Submit exam & results breakdown | P1 | Inside submit modal | 1. Click **Confirm & Submit**. | Navigates to **Results Review** showing Final Score, Scenario Accuracy (70%), Def & Abbr Accuracy (30%), Completion Time, and PASS/FAIL badge. | `[ ]` |
| **TC-035** | Results review filters | P2 | On Results Review screen | 1. Click `Incorrect`, `Scenario`, `Def / Abbr`, and `All` filter buttons. | List filters accurately. Incorrect picks show red with `Your Answer` badge; correct option shows green with `Correct` badge and explanation. | `[ ]` |
| **TC-036** | Candidate test history & best score | P1 | After submitting exam | 1. Click **My Test History**.<br>2. Click **Review Answers**.<br>3. Check **Available Exams**. | New attempt appears in history and opens full review. Exam card now shows `Best: XX%` and **Retake Exam** button. | `[ ]` |
| **TC-037** | Low-time warning & auto-submit | P2 | Optional (5-min test) | 1. Create/publish a test with `5` min time limit.<br>2. Wait until timer `< 02:00` and then `00:00`. | Timer pill turns red below `02:00`. At `00:00`, exam auto-submits without needing a click. | `[ ]` |

### 3.7 Admin Leaderboard (`TS-11`)

| ID | Title | Priority | Preconditions | Steps & Test Data | Expected Result | Status |
| :--- | :--- | :---: | :--- | :--- | :--- | :---: |
| **TC-038** | Global leaderboard ranking | P1 | Logged in as `admin` | 1. Open **Leaderboard**.<br>2. Verify ordering. | Candidates sorted by **Avg Score DESC**, then **Best Score DESC**, then **Avg Time ASC**. Top 3 display Gold/Silver/Bronze rank medals. | `[ ]` |
| **TC-039** | Filter leaderboard by exam | P2 | Multiple exams attempted | 1. Change dropdown from `All Exams` to `AWS SAA-C03 Foundations (Sample)`. | Rankings and Stored Attempt Records update to show only that exam. | `[ ]` |
| **TC-040** | Drill down to candidate history | P2 | On Leaderboard | 1. Click **History** on `Alice Chen`.<br>2. Click **Review** on an attempt.<br>3. Click **Clear User Filter**. | Attempt list filters to Alice only, opens her exact answer sheet, and resets cleanly when cleared. | `[ ]` |

### 3.8 AI & Database Settings & Persistence (`TS-12`, `TS-13`)

| ID | Title | Priority | Preconditions | Steps & Test Data | Expected Result | Status |
| :--- | :--- | :---: | :--- | :--- | :--- | :---: |
| **TC-041** | Inspect DB path & save settings | P2 | Admin → **AI & Database** | 1. Verify **DATABASE PATH** ends with `examforge.db`.<br>2. Change default passing score to `75`.<br>3. Click **Save Configuration**. | Toast confirms save to SQLite. Value remains `75` when leaving and returning to the page. | `[ ]` |
| **TC-042** | External AI failure fallback | P2 | Admin → **AI & Database** | 1. Select `OpenAI-Compatible API`, enter dummy key `sk-invalid-test`, save.<br>2. Generate a 10-question test. | App does **not** crash — gracefully falls back to `Local Exam Synthesizer (API fallback)` and still generates, validates & ranks 10 questions. Remember to switch back to `Local` afterward. | `[ ]` |
| **TC-043** | Persistence across app restart | P1 | After creating users/tests/attempts | 1. Quit ExamForge completely.<br>2. Reopen ExamForge.<br>3. Log in as `admin`. | Created user (`qa_tester1`), published test (`Beta 10Q Medium`), attempt history, leaderboard rankings, and settings are all intact. | `[ ]` |

---

## 4. Test Data

### 4.1 Seeded Accounts (Built into App on First Launch)

| Username | Password | Role | Notes |
| :--- | :--- | :--- | :--- |
| `admin` | `admin123` | Administrator | Full access |
| `alice` | `pass123` | Candidate | Pre-seeded attempt: **90%** (PASS, 6/7 scenario, 3/3 def) |
| `marcus` | `pass123` | Candidate | Pre-seeded attempt: **70%** (PASS, 5/7 scenario, 2/3 def) |

### 4.2 Expected 70 / 30 Distribution Reference

| Selected Count | Scenario-Based (70%) | Definitions & Abbreviations (30%) | Default Time Limit |
| :---: | :---: | :---: | :---: |
| **10** | **7** | **3** | 20 min |
| **30** | **21** | **9** | 60 min |
| **50** | **35** | **15** | 100 min |

### 4.3 Sample Source Document (Copy into `.txt`, `.docx`, `.pdf`, or Paste Box)

Save the text below as:
- `cloud_notes.txt` (plain text)
- `cloud_guide.docx` (Microsoft Word / LibreOffice Writer)
- `cloud_guide.pdf` (Export to PDF from Word / Google Docs / LibreOffice)

```text
AWS & Enterprise Cloud Architecture Study Guide

1. Identity and Access Management (IAM)
Organizations must enforce the principle of least privilege using IAM roles rather than storing static long-term access keys on EC2 instances. Multi-Factor Authentication (MFA) is mandatory for privileged human accounts. Role-Based Access Control (RBAC) simplifies permission management across engineering, finance, and audit teams.

2. Virtual Private Cloud (VPC) Networking
A VPC provides an isolated virtual network defined by a CIDR block such as 10.0.0.0/16. Application and database tiers should run inside private subnets without direct public IPv4 addresses. Private subnet instances that require outbound OS patching must route traffic through a NAT Gateway deployed inside a public subnet, blocking unsolicited inbound connections from the internet.

3. Storage & Content Delivery
Amazon S3 provides durable object storage with lifecycle policies that transition infrequently accessed objects to S3 Standard-IA after 30 days while retaining millisecond retrieval. Global static assets should be served through Amazon CloudFront, a Content Delivery Network (CDN), using Origin Access Control (OAC) to keep the origin S3 bucket private.

4. Databases & High Availability
Production relational databases hosted on Amazon RDS should enable Multi-AZ deployments with synchronous standby replication and automatic DNS failover. Read-heavy reporting workloads can offload traffic to RDS Read Replicas. Core disaster recovery targets are measured using RPO (Recovery Point Objective — maximum acceptable data loss in time) and RTO (Recovery Time Objective — maximum acceptable downtime after an outage).

5. Encryption, Logging & Compliance
Sensitive data at rest on EBS volumes and S3 buckets must be encrypted using AWS KMS customer-managed keys with automatic annual rotation enabled. Data in transit must be protected with TLS 1.3. All API calls and key usage events should be logged centrally with AWS CloudTrail to satisfy SOC 2 and regulatory audit requirements. Every critical service must maintain a clear SLA (Service Level Agreement) defining uptime guarantees.

6. Automated Delivery & Operations
Modern platform teams use CI/CD pipelines to automate build, security scanning, testing, and deployment across development, staging, and production environments. Auto Scaling Groups with scheduled scaling actions prepare compute capacity before predictable business-hour peaks while reducing idle overnight cost. All service-to-service communication uses versioned API contracts authenticated with short-lived tokens.
```

### 4.4 Negative Test Inputs

| Purpose | Input / Action | Expected Behavior |
| :--- | :--- | :--- |
| Short text error | `Hello world test.` (17 chars) | Error banner requiring at least 40 characters |
| Empty title error | Blank title + valid text | Browser/app blocks submission asking for test title |
| Unsupported file | Rename any small file to `sample.jpg` | Error: `Unsupported file type. Please upload a .txt, .md, .docx, or .pdf file.` |
| Duplicate username | Create `alice` again | Error: `Username 'alice' already exists.` |
| Invalid password | Login with `alice` / `wrong` | Error: `Invalid username or password.` |

---

## 5. Beta Tester Sign-Off Sheet

| Field | Value |
| :--- | :--- |
| **Tester Name** | |
| **OS & Version** | |
| **App Version** | `v1.0.0` |
| **Test Date** | |
| **Total Cases Run / Passed / Failed** | `___ / ___ / ___` |
| **Open Bugs Reported (GitHub Issue #s)** | |
| **Recommendation** | `[ ] Ready for Release`  `[ ] Ready with Minor Issues`  `[ ] Hold` |
| **Tester Notes** | |
