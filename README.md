# ExamForge Desktop

**ExamForge** is a local-first, desktop certification exam studio built with **Tauri v2**, **React + TypeScript**, and **SQLite**. Modeled on AWS and Pearson VUE exams, it generates multiple-choice questions from uploaded **TXT, DOCX, or PDF** study material, automatically validates and ranks every question, stores all data locally in SQLite, and provides a full exam runner and admin leaderboard.

> **Desktop-only application** — no external hosting, web server, or cloud database required.

---

## Key Features

### Admin Studio
- **User Management**: Create, edit, assign roles (`admin` / `user`), reset passwords, activate/deactivate, and delete accounts. Password hashes are stored locally using per-user salted stretched SHA-256.
- **AI Test Builder**: Upload `.txt`, `.md`, `.csv`, `.docx`, or `.pdf` files (or paste text directly) to generate exams with:
  - **Question counts**: `10`, `30`, or `50` questions
  - **Complexity levels**: `low`, `medium`, `high`, or `mixed`
  - **Enforced 70 / 30 Blueprint**:
    - `10` questions → **7** scenario-based, **3** definitions & abbreviations
    - `30` questions → **21** scenario-based, **9** definitions & abbreviations
    - `50` questions → **35** scenario-based, **15** definitions & abbreviations
- **Validation & Ranking Pipeline**: Automatically checks schema completeness, unique options, option-length balance, source-text groundedness, scenario framing depth, and near-duplicate similarity (Jaccard), assigning each question a quality score (`0–100`) and ranking items highest-first.
- **Review & Publish**: Inspect validation notes, inline-edit or delete questions, and publish/unpublish exams for candidates.
- **Leaderboard**: View global or per-exam rankings ordered by average score, best score, and completion speed — including Scenario vs. Definition/Abbreviation accuracy and per-user attempt history drill-down.

### Candidate Portal
- **Available Exams**: Browse published exams with blueprint breakdown, complexity, time limit, and personal best score.
- **Exam Runner**: Distraction-free timed exam interface with question navigator grid, flag-for-review, submit confirmation dialog, auto-submit on timeout, and keyboard shortcuts:
  - `A` / `B` / `C` / `D` — Select answer
  - `←` / `→` — Previous / Next question
  - `F` — Flag / unflag question for review
- **Results Review & History**: Detailed score breakdown (Overall, Scenario 70%, Definitions & Abbreviations 30%), question-by-question answer review with explanations, and permanent attempt history in SQLite.

### AI Providers
Configurable in **AI & Database Settings**:
- **Local Exam Synthesizer (default)** — Works 100% offline with zero API keys.
- **OpenAI-Compatible API** — OpenAI, Ollama, LM Studio, or any compatible `/v1` endpoint.
- **Google Gemini API** — Direct Gemini model support.

If an external API is unconfigured or unreachable, ExamForge automatically falls back to the local synthesizer while still running the full validation and ranking pipeline.

---

## Default Local Accounts

ExamForge seeds sample users and a 10-question **AWS SAA-C03 Foundations (Sample)** exam (plus two sample attempts) on first launch:

| Username | Password | Role |
| :--- | :--- | :--- |
| `admin` | `admin123` | Administrator |
| `alice` | `pass123` | Candidate |
| `marcus` | `pass123` | Candidate |

> Change or delete the default accounts from **Manage Users** after initial setup.

---

## Data Storage

All application data (users, password hashes, tests, ranked questions, attempts, answers, and settings) is stored locally in a single SQLite database file (`examforge.db`) inside your OS app data directory. The exact path is shown inside **AI & Database Settings**.

---

## Development Setup

### Prerequisites
- **Node.js** 18+ (22 recommended)
- **Rust** stable (`rustc` / `cargo`)
- **Platform dependencies** for Tauri v2 (on Linux/Ubuntu):
  ```bash
  sudo apt-get install -y libwebkit2gtk-4.1-dev libappindicator3-dev librsvg2-dev patchelf
  ```

### Run Locally
```bash
npm install
npm run tauri dev
```

### Build Frontend / Check Backend
```bash
npm run build
cargo check --manifest-path src-tauri/Cargo.toml
```

---

## Building Desktop Installers

SQLite is compiled with `rusqlite` `bundled`, so no external SQLite library is required on Windows, macOS, or Linux.

| Platform | Command | Output |
| :--- | :--- | :--- |
| Current OS (all targets) | `npm run tauri:build` | Native installers in `src-tauri/target/release/bundle/` |
| Windows | `npm run tauri:build:win` | `.msi` & NSIS `.exe` |
| macOS | `npm run tauri:build:mac` | `.dmg` & `.app` |
| Linux | `npm run tauri:build:linux` | `.deb` & `.AppImage` |

### Cross-Platform Releases (GitHub Actions)
The workflow in [.github/workflows/build.yml](.github/workflows/build.yml) builds native installers for **Windows**, **macOS (Universal Intel + Apple Silicon)**, and **Linux** and uploads them to a draft GitHub Release:
- **Automatic**: Push a version tag (e.g., `git tag v1.0.0 && git push --tags`).
- **Manual**: Go to **Actions → Build Desktop Apps (Windows, macOS, Linux) → Run workflow**.

---

## Project Structure

```text
├── .github/workflows/build.yml   # Cross-platform Tauri CI/CD release workflow
├── src/
│   ├── App.tsx                   # App shell, session & role-based navigation
│   ├── api.ts                    # Typed Tauri IPC invoke() wrapper
│   ├── types.ts                  # Shared TypeScript models
│   ├── index.css                 # Design tokens & desktop UI styles
│   └── components/               # Login, Dashboard, Builder, Catalog, Users, Leaderboard, Runner, Review, History, Settings
└── src-tauri/
    ├── Cargo.toml                # Rust & Tauri dependencies (bundled SQLite)
    ├── tauri.conf.json           # Window, bundle & multi-OS icon configuration
    ├── icons/                    # PNG, ICO (Windows) & ICNS (macOS) icons
    └── src/
        ├── lib.rs                # Tauri setup & IPC command registration
        ├── db.rs                 # SQLite schema, migrations, seeding & queries
        ├── auth.rs               # Salted SHA-256 password hashing & verification
        ├── doc_parser.rs         # Native TXT / DOCX / PDF text extraction
        ├── ai_engine.rs          # AI providers, offline synthesizer, validator & ranker
        └── models.rs             # Shared Serde structs
```

---

## License

See [LICENSE](LICENSE) for details.
