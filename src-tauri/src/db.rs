use crate::auth::{hash_password, needs_rehash, verify_password};
use crate::models::*;
use crate::secrets;
use chrono::Utc;
use rusqlite::{params, Connection, OptionalExtension, Result as SqlResult};
use std::path::PathBuf;
use uuid::Uuid;

const CURRENT_SCHEMA_VERSION: i32 = 3;

pub struct Database {
    pub path: PathBuf,
}

impl Database {
    pub fn open(path: PathBuf) -> Result<Self, String> {
        if let Some(parent) = path.parent() {
            std::fs::create_dir_all(parent).map_err(|e| format!("Failed to create DB dir: {}", e))?;
        }
        let db = Self { path };
        let conn = db.conn()?;
        conn.execute_batch("PRAGMA foreign_keys = ON; PRAGMA journal_mode = WAL;")
            .map_err(|e| e.to_string())?;
        db.init_schema(&conn)?;
        db.run_migrations(&conn)?;
        db.seed_if_empty(&conn)?;
        Ok(db)
    }

    fn conn(&self) -> Result<Connection, String> {
        let conn = Connection::open(&self.path).map_err(|e| format!("SQLite open error: {}", e))?;
        conn.execute_batch("PRAGMA foreign_keys = ON;")
            .map_err(|e| e.to_string())?;
        Ok(conn)
    }

    fn init_schema(&self, conn: &Connection) -> Result<(), String> {
        conn.execute_batch(
            "
            CREATE TABLE IF NOT EXISTS users (
                id TEXT PRIMARY KEY,
                username TEXT NOT NULL UNIQUE COLLATE NOCASE,
                full_name TEXT NOT NULL,
                email TEXT NOT NULL,
                role TEXT NOT NULL CHECK(role IN ('admin', 'user')),
                password_hash TEXT NOT NULL,
                is_active INTEGER NOT NULL DEFAULT 1,
                must_change_password INTEGER NOT NULL DEFAULT 0,
                created_at TEXT NOT NULL
            );

            CREATE TABLE IF NOT EXISTS tests (
                id TEXT PRIMARY KEY,
                title TEXT NOT NULL,
                description TEXT NOT NULL,
                source_filename TEXT NOT NULL,
                source_type TEXT NOT NULL,
                source_text TEXT NOT NULL,
                exam_style TEXT NOT NULL,
                question_count INTEGER NOT NULL,
                scenario_count INTEGER NOT NULL,
                definition_count INTEGER NOT NULL,
                complexity TEXT NOT NULL,
                time_limit_minutes INTEGER NOT NULL,
                passing_score REAL NOT NULL,
                status TEXT NOT NULL CHECK(status IN ('draft', 'published')),
                avg_quality_score REAL NOT NULL,
                ai_engine_used TEXT NOT NULL,
                created_by TEXT NOT NULL REFERENCES users(id),
                created_at TEXT NOT NULL
            );

            CREATE TABLE IF NOT EXISTS questions (
                id TEXT PRIMARY KEY,
                test_id TEXT NOT NULL REFERENCES tests(id) ON DELETE CASCADE,
                rank_order INTEGER NOT NULL,
                q_type TEXT NOT NULL CHECK(q_type IN ('scenario', 'definition')),
                complexity TEXT NOT NULL CHECK(complexity IN ('low', 'medium', 'high')),
                topic TEXT NOT NULL,
                prompt TEXT NOT NULL,
                options_json TEXT NOT NULL,
                correct_index INTEGER NOT NULL,
                explanation TEXT NOT NULL,
                quality_score REAL NOT NULL,
                validation_status TEXT NOT NULL CHECK(validation_status IN ('valid', 'warning', 'flagged')),
                validation_notes_json TEXT NOT NULL,
                source_excerpt TEXT NOT NULL
            );

            CREATE TABLE IF NOT EXISTS attempts (
                id TEXT PRIMARY KEY,
                test_id TEXT NOT NULL REFERENCES tests(id) ON DELETE CASCADE,
                user_id TEXT NOT NULL REFERENCES users(id) ON DELETE CASCADE,
                total_questions INTEGER NOT NULL,
                correct_count INTEGER NOT NULL,
                score_percent REAL NOT NULL,
                passed INTEGER NOT NULL,
                scenario_correct INTEGER NOT NULL,
                scenario_total INTEGER NOT NULL,
                definition_correct INTEGER NOT NULL,
                definition_total INTEGER NOT NULL,
                duration_seconds INTEGER NOT NULL,
                submitted_at TEXT NOT NULL
            );

            CREATE TABLE IF NOT EXISTS attempt_answers (
                id TEXT PRIMARY KEY,
                attempt_id TEXT NOT NULL REFERENCES attempts(id) ON DELETE CASCADE,
                question_id TEXT NOT NULL REFERENCES questions(id) ON DELETE CASCADE,
                selected_index INTEGER,
                is_correct INTEGER NOT NULL,
                flagged INTEGER NOT NULL DEFAULT 0
            );

            CREATE TABLE IF NOT EXISTS settings (
                key TEXT PRIMARY KEY,
                value TEXT NOT NULL
            );

            CREATE TABLE IF NOT EXISTS in_progress_attempts (
                user_id TEXT NOT NULL REFERENCES users(id) ON DELETE CASCADE,
                test_id TEXT NOT NULL REFERENCES tests(id) ON DELETE CASCADE,
                current_index INTEGER NOT NULL DEFAULT 0,
                remaining_seconds INTEGER NOT NULL,
                answers_json TEXT NOT NULL,
                flagged_json TEXT NOT NULL,
                updated_at TEXT NOT NULL,
                PRIMARY KEY (user_id, test_id)
            );

            CREATE INDEX IF NOT EXISTS idx_questions_test ON questions(test_id);
            CREATE INDEX IF NOT EXISTS idx_attempts_user ON attempts(user_id);
            CREATE INDEX IF NOT EXISTS idx_attempts_test ON attempts(test_id);
            CREATE INDEX IF NOT EXISTS idx_attempt_answers_attempt ON attempt_answers(attempt_id);
            ",
        )
        .map_err(|e| format!("Schema init error: {}", e))?;
        Ok(())
    }

    fn run_migrations(&self, conn: &Connection) -> Result<(), String> {
        let mut version: i32 = conn
            .query_row("PRAGMA user_version", [], |r| r.get(0))
            .map_err(|e| format!("Failed to read schema version: {}", e))?;

        if version < 1 {
            conn.execute_batch("PRAGMA user_version = 1;")
                .map_err(|e| format!("Migration v1 failed: {}", e))?;
            version = 1;
        }

        if version < 2 {
            // Idempotently add must_change_password to existing v1 databases.
            let mut has_col = false;
            let mut stmt = conn
                .prepare("PRAGMA table_info(users)")
                .map_err(|e| e.to_string())?;
            let cols = stmt
                .query_map([], |r| r.get::<_, String>(1))
                .map_err(|e| e.to_string())?;
            for c in cols {
                if c.map_err(|e| e.to_string())? == "must_change_password" {
                    has_col = true;
                }
            }
            drop(stmt);

            if !has_col {
                conn.execute_batch(
                    "ALTER TABLE users ADD COLUMN must_change_password INTEGER NOT NULL DEFAULT 0;",
                )
                .map_err(|e| format!("Migration v2 ALTER failed: {}", e))?;
            }

            // Require password rotation for the seeded default admin only if it still uses 'admin123'.
            let admin_hash: Option<String> = conn
                .query_row(
                    "SELECT password_hash FROM users WHERE id = 'usr-admin-001'",
                    [],
                    |r| r.get(0),
                )
                .optional()
                .map_err(|e| e.to_string())?;
            if let Some(h) = admin_hash {
                if verify_password("admin123", &h) {
                    let _ = conn.execute(
                        "UPDATE users SET must_change_password = 1 WHERE id = 'usr-admin-001'",
                        [],
                    );
                }
            }

            conn.execute_batch("PRAGMA user_version = 2;")
                .map_err(|e| format!("Migration v2 version bump failed: {}", e))?;
            version = 2;
        }

        if version < 3 {
            conn.execute_batch(&format!(
                "CREATE TABLE IF NOT EXISTS in_progress_attempts (
                    user_id TEXT NOT NULL REFERENCES users(id) ON DELETE CASCADE,
                    test_id TEXT NOT NULL REFERENCES tests(id) ON DELETE CASCADE,
                    current_index INTEGER NOT NULL DEFAULT 0,
                    remaining_seconds INTEGER NOT NULL,
                    answers_json TEXT NOT NULL,
                    flagged_json TEXT NOT NULL,
                    updated_at TEXT NOT NULL,
                    PRIMARY KEY (user_id, test_id)
                );
                PRAGMA user_version = {};",
                CURRENT_SCHEMA_VERSION
            ))
            .map_err(|e| format!("Migration v3 failed: {}", e))?;
        }

        Ok(())
    }

    fn seed_if_empty(&self, conn: &Connection) -> Result<(), String> {
        let user_count: i64 = conn
            .query_row("SELECT COUNT(*) FROM users", [], |r| r.get(0))
            .map_err(|e| e.to_string())?;
        if user_count > 0 {
            return Ok(());
        }

        let now = Utc::now().to_rfc3339();
        let admin_id = "usr-admin-001";
        let alice_id = "usr-alice-002";
        let marcus_id = "usr-marcus-003";

        let admin_hash = hash_password("admin123");
        let user_hash = hash_password("pass123");

        conn.execute(
            "INSERT INTO users (id, username, full_name, email, role, password_hash, is_active, must_change_password, created_at)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, 1, 1, ?7)",
            params![admin_id, "admin", "System Administrator", "admin@examforge.local", "admin", admin_hash, now],
        ).map_err(|e| e.to_string())?;

        conn.execute(
            "INSERT INTO users (id, username, full_name, email, role, password_hash, is_active, must_change_password, created_at)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, 1, 0, ?7)",
            params![alice_id, "alice", "Alice Chen", "alice.chen@examforge.local", "user", user_hash, now],
        ).map_err(|e| e.to_string())?;

        conn.execute(
            "INSERT INTO users (id, username, full_name, email, role, password_hash, is_active, must_change_password, created_at)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, 1, 0, ?7)",
            params![marcus_id, "marcus", "Marcus Patel", "marcus.patel@examforge.local", "user", user_hash, now],
        ).map_err(|e| e.to_string())?;

        // Default settings
        let defaults = [
            ("ai_provider", "local"),
            ("api_base_url", "https://api.openai.com/v1"),
            ("api_key", ""),
            ("model_name", "gpt-4o-mini"),
            ("default_passing_score", "70"),
        ];
        for (k, v) in defaults {
            conn.execute(
                "INSERT OR IGNORE INTO settings (key, value) VALUES (?1, ?2)",
                params![k, v],
            ).map_err(|e| e.to_string())?;
        }

        // Seed a realistic 10-question AWS SAA-C03 sample exam (7 scenario / 3 definition)
        let test_id = "tst-aws-saa-sample";
        let sample_source = "Amazon Web Services (AWS) Solutions Architect Associate sample blueprint covering VPC networking, Amazon S3 storage classes, IAM least-privilege policies, RDS Multi-AZ high availability, Auto Scaling Groups, CloudFront CDN caching, KMS encryption, and core abbreviations such as RPO, RTO, and CIDR.";
        conn.execute(
            "INSERT INTO tests (
                id, title, description, source_filename, source_type, source_text,
                exam_style, question_count, scenario_count, definition_count,
                complexity, time_limit_minutes, passing_score, status,
                avg_quality_score, ai_engine_used, created_by, created_at
            ) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, 10, 7, 3, 'medium', 20, 70.0, 'published', 91.4, 'Seeded Blueprint (AWS SAA-C03)', ?8, ?9)",
            params![
                test_id,
                "AWS SAA-C03 Foundations (Sample)",
                "Sample 10-question certification practice exam following the strict 70% scenario-based / 30% definition & abbreviation split.",
                "aws-saa-c03-guide.txt",
                "txt",
                sample_source,
                "AWS Certification",
                admin_id,
                now
            ],
        ).map_err(|e| e.to_string())?;

        struct SeedQ {
            id: &'static str,
            rank: i32,
            q_type: &'static str,
            complexity: &'static str,
            topic: &'static str,
            prompt: &'static str,
            options: [&'static str; 4],
            correct: i32,
            explanation: &'static str,
            score: f64,
        }

        let seed_questions = vec![
            SeedQ {
                id: "q-seed-01", rank: 1, q_type: "scenario", complexity: "medium", topic: "Amazon S3",
                prompt: "A healthcare startup stores diagnostic images in Amazon S3. The images are accessed frequently for the first 30 days, rarely after 30 days, and must remain retrievable within milliseconds for regulatory audits lasting 5 years. Which solution is MOST cost-effective?",
                options: [
                    "Transition objects to S3 Standard-IA after 30 days using an S3 Lifecycle policy",
                    "Transition objects to S3 Glacier Deep Archive after 30 days",
                    "Enable S3 Cross-Region Replication to a second S3 Standard bucket",
                    "Move objects to Amazon EBS gp3 volumes attached to an EC2 instance"
                ],
                correct: 0,
                explanation: "S3 Standard-IA lowers storage costs for infrequently accessed data while still guaranteeing millisecond first-byte retrieval. Glacier Deep Archive takes hours to restore.",
                score: 96.0,
            },
            SeedQ {
                id: "q-seed-02", rank: 2, q_type: "scenario", complexity: "medium", topic: "High Availability",
                prompt: "An e-commerce company runs a critical PostgreSQL database on Amazon RDS in a single Availability Zone. During maintenance or an AZ outage, the application must automatically fail over with minimal downtime and zero manual intervention. What should the solutions architect configure?",
                options: [
                    "Deploy an RDS Read Replica in the same Availability Zone",
                    "Enable Amazon RDS Multi-AZ deployment with automatic failover",
                    "Schedule hourly EBS snapshots copied to Amazon S3",
                    "Migrate the database to an EC2 instance running inside an Auto Scaling Group"
                ],
                correct: 1,
                explanation: "RDS Multi-AZ maintains a synchronous standby replica in a different Availability Zone and performs automatic DNS failover during outages or maintenance.",
                score: 95.0,
            },
            SeedQ {
                id: "q-seed-03", rank: 3, q_type: "scenario", complexity: "high", topic: "VPC Networking",
                prompt: "Application servers running inside private VPC subnets must download OS security patches from the internet, yet external users on the internet must never be allowed to initiate inbound connections to these servers. Which architecture meets this requirement?",
                options: [
                    "Attach an Internet Gateway directly to the private subnet route table",
                    "Assign public IPv4 addresses to each application server and restrict the security group",
                    "Deploy a NAT Gateway in a public subnet and route private subnet 0.0.0.0/0 traffic to it",
                    "Create a VPC Peering connection to the default VPC in another Region"
                ],
                correct: 2,
                explanation: "A NAT Gateway in a public subnet allows outbound-only internet connectivity for private subnet resources while blocking unsolicited inbound connections.",
                score: 94.0,
            },
            SeedQ {
                id: "q-seed-04", rank: 4, q_type: "scenario", complexity: "medium", topic: "IAM Security",
                prompt: "A microservice running on Amazon EC2 needs read-only access to a specific Amazon S3 bucket. Security policy forbids storing long-term AWS access keys on the instance file system. What is the BEST approach?",
                options: [
                    "Create an IAM user, download the access keys, and encrypt them in a local .env file",
                    "Attach an IAM Role with a least-privilege S3 read policy to the EC2 instance profile",
                    "Make the S3 bucket publicly readable using a bucket policy",
                    "Share the root account credentials via AWS Secrets Manager"
                ],
                correct: 1,
                explanation: "IAM Roles attached via instance profiles provide short-lived, automatically rotated temporary credentials through the instance metadata service without storing static keys.",
                score: 93.0,
            },
            SeedQ {
                id: "q-seed-05", rank: 5, q_type: "scenario", complexity: "high", topic: "CloudFront & Caching",
                prompt: "A global media portal serves static images and video thumbnails stored in an Amazon S3 bucket in us-east-1. Users in Europe and Asia report high latency when loading assets. Which change delivers the lowest latency while protecting the bucket from direct public access?",
                options: [
                    "Use Amazon CloudFront with Origin Access Control (OAC) pointing to the private S3 bucket",
                    "Increase the EC2 instance size serving the API responses",
                    "Move the S3 bucket to eu-central-1 and enable S3 Transfer Acceleration only",
                    "Disable TLS 1.3 to reduce handshake overhead for distant users"
                ],
                correct: 0,
                explanation: "CloudFront caches assets at global edge locations close to viewers and uses Origin Access Control (OAC) to keep the underlying S3 bucket private.",
                score: 92.0,
            },
            SeedQ {
                id: "q-seed-06", rank: 6, q_type: "scenario", complexity: "medium", topic: "Auto Scaling",
                prompt: "An analytics portal experiences predictable traffic spikes every weekday between 09:00 and 17:00 UTC, followed by near-zero load overnight. The team wants to optimize EC2 compute costs without slow cold-start reactions at 09:00 UTC. Which scaling strategy fits best?",
                options: [
                    "Configure scheduled scaling actions to increase capacity right before 09:00 UTC and scale down after 17:00 UTC",
                    "Keep peak capacity running 24/7 with Dedicated Hosts",
                    "Manually terminate and relaunch EC2 instances every morning",
                    "Replace the Auto Scaling Group with a single very large EC2 instance"
                ],
                correct: 0,
                explanation: "Scheduled scaling anticipates predictable recurring demand patterns so instances are already healthy before peak traffic begins and terminated after hours.",
                score: 90.0,
            },
            SeedQ {
                id: "q-seed-07", rank: 7, q_type: "scenario", complexity: "high", topic: "Data Encryption",
                prompt: "A financial compliance team requires all data written to Amazon EBS and S3 to be encrypted using customer-managed keys with annual automatic key rotation and strict audit logs of every decrypt API call. Which service combination satisfies this?",
                options: [
                    "Base64 encoding in application code with Amazon CloudWatch Logs",
                    "AWS KMS customer-managed keys (CMKs) with automatic rotation enabled and AWS CloudTrail",
                    "Client-side XOR obfuscation stored inside a private Git repository",
                    "Amazon Route 53 Resolver DNSSEC signing with VPC Flow Logs"
                ],
                correct: 1,
                explanation: "AWS KMS supports customer-managed keys with automatic annual rotation, and AWS CloudTrail records every key usage event for compliance auditing.",
                score: 89.0,
            },
            SeedQ {
                id: "q-seed-08", rank: 8, q_type: "definition", complexity: "low", topic: "Disaster Recovery",
                prompt: "In cloud disaster recovery planning, what does the abbreviation RPO stand for?",
                options: [
                    "Recovery Point Objective — the maximum acceptable amount of data loss measured in time",
                    "Resource Provisioning Order — the sequence in which VPC subnets are created",
                    "Regional Performance Offset — the latency delta between two AWS Regions",
                    "Runtime Patching Option — the automated EC2 operating system update window"
                ],
                correct: 0,
                explanation: "RPO (Recovery Point Objective) defines the maximum acceptable age of files/data recovered from backup storage after a disruption.",
                score: 88.0,
            },
            SeedQ {
                id: "q-seed-09", rank: 9, q_type: "definition", complexity: "low", topic: "Disaster Recovery",
                prompt: "Which statement accurately defines RTO (Recovery Time Objective)?",
                options: [
                    "The maximum acceptable duration a system can remain unavailable after a failure before business impact exceeds tolerance",
                    "The total number of read replicas permitted per Amazon RDS cluster",
                    "The cryptographic hash algorithm used to validate IAM signatures",
                    "The billing interval at which Reserved Instances are amortized"
                ],
                correct: 0,
                explanation: "RTO (Recovery Time Objective) specifies the target maximum time allowed to restore a service to normal operation after an outage.",
                score: 86.0,
            },
            SeedQ {
                id: "q-seed-10", rank: 10, q_type: "definition", complexity: "medium", topic: "VPC Networking",
                prompt: "What does the networking abbreviation CIDR represent?",
                options: [
                    "Classless Inter-Domain Routing — a method for allocating IP addresses and routing blocks using prefix lengths",
                    "Cloud Identity Directory Registry — a managed Active Directory connector",
                    "Centralized Ingress Data Relay — an alternative name for a NAT instance",
                    "Container Image Distribution Repository — a private Docker registry"
                ],
                correct: 0,
                explanation: "CIDR (Classless Inter-Domain Routing) uses slash notation (such as 10.0.0.0/16) to define variable-length subnet masks for efficient IP allocation.",
                score: 85.0,
            },
        ];

        for q in &seed_questions {
            let options_json = serde_json::to_string(&q.options).unwrap();
            let notes_json = serde_json::to_string(&vec!["Schema verified", "Grounded in blueprint"]).unwrap();
            conn.execute(
                "INSERT INTO questions (
                    id, test_id, rank_order, q_type, complexity, topic, prompt,
                    options_json, correct_index, explanation, quality_score,
                    validation_status, validation_notes_json, source_excerpt
                ) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, 'valid', ?12, ?13)",
                params![
                    q.id, test_id, q.rank, q.q_type, q.complexity, q.topic, q.prompt,
                    options_json, q.correct, q.explanation, q.score, notes_json,
                    "AWS SAA-C03 Sample Exam Blueprint"
                ],
            ).map_err(|e| e.to_string())?;
        }

        // Seed 2 realistic attempts so leaderboard has data on first launch
        let alice_attempt = "att-seed-alice-01";
        conn.execute(
            "INSERT INTO attempts (
                id, test_id, user_id, total_questions, correct_count, score_percent,
                passed, scenario_correct, scenario_total, definition_correct, definition_total,
                duration_seconds, submitted_at
            ) VALUES (?1, ?2, ?3, 10, 9, 90.0, 1, 6, 7, 3, 3, 642, ?4)",
            params![alice_attempt, test_id, alice_id, now],
        ).map_err(|e| e.to_string())?;

        for (i, q) in seed_questions.iter().enumerate() {
            let sel = if i == 6 { (q.correct + 1) % 4 } else { q.correct };
            let ok = if sel == q.correct { 1 } else { 0 };
            conn.execute(
                "INSERT INTO attempt_answers (id, attempt_id, question_id, selected_index, is_correct, flagged)
                 VALUES (?1, ?2, ?3, ?4, ?5, 0)",
                params![Uuid::new_v4().to_string(), alice_attempt, q.id, sel, ok],
            ).map_err(|e| e.to_string())?;
        }

        let marcus_attempt = "att-seed-marcus-01";
        conn.execute(
            "INSERT INTO attempts (
                id, test_id, user_id, total_questions, correct_count, score_percent,
                passed, scenario_correct, scenario_total, definition_correct, definition_total,
                duration_seconds, submitted_at
            ) VALUES (?1, ?2, ?3, 10, 7, 70.0, 1, 5, 7, 2, 3, 785, ?4)",
            params![marcus_attempt, test_id, marcus_id, now],
        ).map_err(|e| e.to_string())?;

        for (i, q) in seed_questions.iter().enumerate() {
            let sel = if i == 2 || i == 4 || i == 9 { (q.correct + 1) % 4 } else { q.correct };
            let ok = if sel == q.correct { 1 } else { 0 };
            conn.execute(
                "INSERT INTO attempt_answers (id, attempt_id, question_id, selected_index, is_correct, flagged)
                 VALUES (?1, ?2, ?3, ?4, ?5, 0)",
                params![Uuid::new_v4().to_string(), marcus_attempt, q.id, sel, ok],
            ).map_err(|e| e.to_string())?;
        }

        Ok(())
    }

    // ---- Auth & Users ----

    pub fn login(&self, username: &str, password: &str) -> Result<User, String> {
        let conn = self.conn()?;
        let row: Option<(User, String)> = conn
            .query_row(
                "SELECT id, username, full_name, email, role, is_active, must_change_password, created_at, password_hash
                 FROM users WHERE username = ?1 COLLATE NOCASE",
                params![username.trim()],
                |r| {
                    Ok((
                        User {
                            id: r.get(0)?,
                            username: r.get(1)?,
                            full_name: r.get(2)?,
                            email: r.get(3)?,
                            role: r.get(4)?,
                            is_active: r.get::<_, i32>(5)? == 1,
                            must_change_password: r.get::<_, i32>(6)? == 1,
                            created_at: r.get(7)?,
                        },
                        r.get::<_, String>(8)?,
                    ))
                },
            )
            .optional()
            .map_err(|e| e.to_string())?;

        let Some((user, hash)) = row else {
            return Err("Invalid username or password.".into());
        };
        if !user.is_active {
            return Err("This account has been deactivated by an administrator.".into());
        }
        if !verify_password(password, &hash) {
            return Err("Invalid username or password.".into());
        }
        // Transparently upgrade legacy SHA-256 hashes to Argon2id on successful sign-in.
        if needs_rehash(&hash) {
            let upgraded = hash_password(password);
            let _ = conn.execute(
                "UPDATE users SET password_hash = ?1 WHERE id = ?2",
                params![upgraded, user.id],
            );
        }
        Ok(user)
    }

    pub fn change_own_password(
        &self,
        user_id: &str,
        current_password: &str,
        new_password: &str,
    ) -> Result<User, String> {
        if new_password.len() < 8 {
            return Err("New password must be at least 8 characters.".into());
        }
        if new_password == current_password {
            return Err("New password must be different from your current password.".into());
        }
        let conn = self.conn()?;
        let stored_hash: String = conn
            .query_row(
                "SELECT password_hash FROM users WHERE id = ?1",
                params![user_id],
                |r| r.get(0),
            )
            .map_err(|_| "User not found.".to_string())?;

        if !verify_password(current_password, &stored_hash) {
            return Err("Current password is incorrect.".into());
        }

        let new_hash = hash_password(new_password);
        conn.execute(
            "UPDATE users SET password_hash = ?1, must_change_password = 0 WHERE id = ?2",
            params![new_hash, user_id],
        )
        .map_err(|e| e.to_string())?;

        conn.query_row(
            "SELECT id, username, full_name, email, role, is_active, must_change_password, created_at
             FROM users WHERE id = ?1",
            params![user_id],
            |r| {
                Ok(User {
                    id: r.get(0)?,
                    username: r.get(1)?,
                    full_name: r.get(2)?,
                    email: r.get(3)?,
                    role: r.get(4)?,
                    is_active: r.get::<_, i32>(5)? == 1,
                    must_change_password: r.get::<_, i32>(6)? == 1,
                    created_at: r.get(7)?,
                })
            },
        )
        .map_err(|e| e.to_string())
    }

    pub fn list_users(&self) -> Result<Vec<User>, String> {
        let conn = self.conn()?;
        let mut stmt = conn
            .prepare(
                "SELECT id, username, full_name, email, role, is_active, must_change_password, created_at
                 FROM users ORDER BY role ASC, created_at DESC",
            )
            .map_err(|e| e.to_string())?;
        let rows = stmt
            .query_map([], |r| {
                Ok(User {
                    id: r.get(0)?,
                    username: r.get(1)?,
                    full_name: r.get(2)?,
                    email: r.get(3)?,
                    role: r.get(4)?,
                    is_active: r.get::<_, i32>(5)? == 1,
                    must_change_password: r.get::<_, i32>(6)? == 1,
                    created_at: r.get(7)?,
                })
            })
            .map_err(|e| e.to_string())?;
        let mut out = Vec::new();
        for item in rows {
            out.push(item.map_err(|e| e.to_string())?);
        }
        Ok(out)
    }

    pub fn create_user(&self, req: CreateUserRequest) -> Result<User, String> {
        let username = req.username.trim();
        if username.len() < 3 {
            return Err("Username must be at least 3 characters.".into());
        }
        if req.password.len() < 4 {
            return Err("Password must be at least 4 characters.".into());
        }
        let role = if req.role == "admin" { "admin" } else { "user" };
        let conn = self.conn()?;
        let id = format!("usr-{}", Uuid::new_v4().simple());
        let now = Utc::now().to_rfc3339();
        let hash = hash_password(&req.password);

        conn.execute(
            "INSERT INTO users (id, username, full_name, email, role, password_hash, is_active, must_change_password, created_at)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, 1, 0, ?7)",
            params![
                id,
                username,
                req.full_name.trim(),
                req.email.trim(),
                role,
                hash,
                now
            ],
        )
        .map_err(|e| {
            if e.to_string().contains("UNIQUE") {
                format!("Username '{}' already exists.", username)
            } else {
                e.to_string()
            }
        })?;

        Ok(User {
            id,
            username: username.to_string(),
            full_name: req.full_name.trim().to_string(),
            email: req.email.trim().to_string(),
            role: role.to_string(),
            is_active: true,
            must_change_password: false,
            created_at: now,
        })
    }

    pub fn update_user(&self, req: UpdateUserRequest) -> Result<User, String> {
        let conn = self.conn()?;
        let role = if req.role == "admin" { "admin" } else { "user" };
        let active_int = if req.is_active { 1 } else { 0 };

        conn.execute(
            "UPDATE users SET full_name = ?1, email = ?2, role = ?3, is_active = ?4 WHERE id = ?5",
            params![req.full_name.trim(), req.email.trim(), role, active_int, req.id],
        )
        .map_err(|e| e.to_string())?;

        if let Some(pw) = req.new_password {
            if !pw.trim().is_empty() {
                if pw.len() < 4 {
                    return Err("New password must be at least 4 characters.".into());
                }
                let hash = hash_password(&pw);
                conn.execute(
                    "UPDATE users SET password_hash = ?1, must_change_password = 0 WHERE id = ?2",
                    params![hash, req.id],
                )
                .map_err(|e| e.to_string())?;
            }
        }

        conn.query_row(
            "SELECT id, username, full_name, email, role, is_active, must_change_password, created_at FROM users WHERE id = ?1",
            params![req.id],
            |r| {
                Ok(User {
                    id: r.get(0)?,
                    username: r.get(1)?,
                    full_name: r.get(2)?,
                    email: r.get(3)?,
                    role: r.get(4)?,
                    is_active: r.get::<_, i32>(5)? == 1,
                    must_change_password: r.get::<_, i32>(6)? == 1,
                    created_at: r.get(7)?,
                })
            },
        )
        .map_err(|e| e.to_string())
    }

    pub fn delete_user(&self, user_id: &str) -> Result<(), String> {
        let conn = self.conn()?;
        let role: String = conn
            .query_row("SELECT role FROM users WHERE id = ?1", params![user_id], |r| r.get(0))
            .map_err(|_| "User not found.".to_string())?;
        if role == "admin" {
            let admin_count: i64 = conn
                .query_row("SELECT COUNT(*) FROM users WHERE role = 'admin'", [], |r| r.get(0))
                .map_err(|e| e.to_string())?;
            if admin_count <= 1 {
                return Err("Cannot delete the last remaining administrator.".into());
            }
        }
        conn.execute("DELETE FROM users WHERE id = ?1", params![user_id])
            .map_err(|e| e.to_string())?;
        Ok(())
    }

    // ---- Tests & Questions ----

    pub fn save_generated_test(
        &self,
        req: &GenerateTestRequest,
        engine_used: &str,
        questions: &[Question],
    ) -> Result<TestDetail, String> {
        let mut conn = self.conn()?;
        let tx = conn.transaction().map_err(|e| e.to_string())?;

        let test_id = format!("tst-{}", Uuid::new_v4().simple());
        let now = Utc::now().to_rfc3339();
        let scenario_count = questions.iter().filter(|q| q.q_type == "scenario").count() as i32;
        let definition_count = questions.iter().filter(|q| q.q_type == "definition").count() as i32;
        let avg_quality = if questions.is_empty() {
            0.0
        } else {
            questions.iter().map(|q| q.quality_score).sum::<f64>() / questions.len() as f64
        };

        tx.execute(
            "INSERT INTO tests (
                id, title, description, source_filename, source_type, source_text,
                exam_style, question_count, scenario_count, definition_count,
                complexity, time_limit_minutes, passing_score, status,
                avg_quality_score, ai_engine_used, created_by, created_at
            ) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12, ?13, 'draft', ?14, ?15, ?16, ?17)",
            params![
                test_id,
                req.title.trim(),
                req.description.trim(),
                req.source_filename,
                req.source_type,
                req.source_text,
                req.exam_style,
                questions.len() as i32,
                scenario_count,
                definition_count,
                req.complexity,
                req.time_limit_minutes,
                req.passing_score,
                avg_quality,
                engine_used,
                req.created_by,
                now
            ],
        )
        .map_err(|e| e.to_string())?;

        let mut saved_questions = Vec::with_capacity(questions.len());
        for (idx, q) in questions.iter().enumerate() {
            let qid = format!("q-{}", Uuid::new_v4().simple());
            let rank = (idx + 1) as i32;
            let options_json = serde_json::to_string(&q.options).map_err(|e| e.to_string())?;
            let notes_json = serde_json::to_string(&q.validation_notes).map_err(|e| e.to_string())?;
            tx.execute(
                "INSERT INTO questions (
                    id, test_id, rank_order, q_type, complexity, topic, prompt,
                    options_json, correct_index, explanation, quality_score,
                    validation_status, validation_notes_json, source_excerpt
                ) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12, ?13, ?14)",
                params![
                    qid,
                    test_id,
                    rank,
                    q.q_type,
                    q.complexity,
                    q.topic,
                    q.prompt,
                    options_json,
                    q.correct_index,
                    q.explanation,
                    q.quality_score,
                    q.validation_status,
                    notes_json,
                    q.source_excerpt
                ],
            )
            .map_err(|e| e.to_string())?;

            let mut sq = q.clone();
            sq.id = qid;
            sq.test_id = test_id.clone();
            sq.rank_order = rank;
            saved_questions.push(sq);
        }

        tx.commit().map_err(|e| e.to_string())?;
        self.get_test_detail(&test_id)
    }

    pub fn list_tests(&self, published_only: bool, user_id: Option<&str>) -> Result<Vec<TestSummary>, String> {
        let conn = self.conn()?;
        let sql = if published_only {
            "SELECT t.id, t.title, t.description, t.source_filename, t.source_type,
                    t.exam_style, t.question_count, t.scenario_count, t.definition_count,
                    t.complexity, t.time_limit_minutes, t.passing_score, t.status,
                    t.avg_quality_score, t.ai_engine_used, t.created_by,
                    COALESCE(u.full_name, 'Admin'), t.created_at,
                    (SELECT COUNT(*) FROM attempts a WHERE a.test_id = t.id)
             FROM tests t
             LEFT JOIN users u ON u.id = t.created_by
             WHERE t.status = 'published'
             ORDER BY t.created_at DESC"
        } else {
            "SELECT t.id, t.title, t.description, t.source_filename, t.source_type,
                    t.exam_style, t.question_count, t.scenario_count, t.definition_count,
                    t.complexity, t.time_limit_minutes, t.passing_score, t.status,
                    t.avg_quality_score, t.ai_engine_used, t.created_by,
                    COALESCE(u.full_name, 'Admin'), t.created_at,
                    (SELECT COUNT(*) FROM attempts a WHERE a.test_id = t.id)
             FROM tests t
             LEFT JOIN users u ON u.id = t.created_by
             ORDER BY t.created_at DESC"
        };

        let mut stmt = conn.prepare(sql).map_err(|e| e.to_string())?;
        let rows = stmt
            .query_map([], |r| {
                Ok(TestSummary {
                    id: r.get(0)?,
                    title: r.get(1)?,
                    description: r.get(2)?,
                    source_filename: r.get(3)?,
                    source_type: r.get(4)?,
                    exam_style: r.get(5)?,
                    question_count: r.get(6)?,
                    scenario_count: r.get(7)?,
                    definition_count: r.get(8)?,
                    complexity: r.get(9)?,
                    time_limit_minutes: r.get(10)?,
                    passing_score: r.get(11)?,
                    status: r.get(12)?,
                    avg_quality_score: r.get(13)?,
                    ai_engine_used: r.get(14)?,
                    created_by: r.get(15)?,
                    created_by_name: r.get(16)?,
                    created_at: r.get(17)?,
                    attempts_count: r.get(18)?,
                    best_user_score: None,
                })
            })
            .map_err(|e| e.to_string())?;

        let mut out = Vec::new();
        for item in rows {
            let mut summary = item.map_err(|e| e.to_string())?;
            if let Some(uid) = user_id {
                let best: Option<f64> = conn
                    .query_row(
                        "SELECT MAX(score_percent) FROM attempts WHERE test_id = ?1 AND user_id = ?2",
                        params![summary.id, uid],
                        |r| r.get(0),
                    )
                    .optional()
                    .map_err(|e| e.to_string())?
                    .flatten();
                summary.best_user_score = best;
            }
            out.push(summary);
        }
        Ok(out)
    }

    pub fn get_test_detail(&self, test_id: &str) -> Result<TestDetail, String> {
        let conn = self.conn()?;
        let summary = conn
            .query_row(
                "SELECT t.id, t.title, t.description, t.source_filename, t.source_type,
                        t.exam_style, t.question_count, t.scenario_count, t.definition_count,
                        t.complexity, t.time_limit_minutes, t.passing_score, t.status,
                        t.avg_quality_score, t.ai_engine_used, t.created_by,
                        COALESCE(u.full_name, 'Admin'), t.created_at,
                        (SELECT COUNT(*) FROM attempts a WHERE a.test_id = t.id)
                 FROM tests t
                 LEFT JOIN users u ON u.id = t.created_by
                 WHERE t.id = ?1",
                params![test_id],
                |r| {
                    Ok(TestSummary {
                        id: r.get(0)?,
                        title: r.get(1)?,
                        description: r.get(2)?,
                        source_filename: r.get(3)?,
                        source_type: r.get(4)?,
                        exam_style: r.get(5)?,
                        question_count: r.get(6)?,
                        scenario_count: r.get(7)?,
                        definition_count: r.get(8)?,
                        complexity: r.get(9)?,
                        time_limit_minutes: r.get(10)?,
                        passing_score: r.get(11)?,
                        status: r.get(12)?,
                        avg_quality_score: r.get(13)?,
                        ai_engine_used: r.get(14)?,
                        created_by: r.get(15)?,
                        created_by_name: r.get(16)?,
                        created_at: r.get(17)?,
                        attempts_count: r.get(18)?,
                        best_user_score: None,
                    })
                },
            )
            .map_err(|e| format!("Test not found: {}", e))?;

        let questions = self.load_questions(&conn, test_id)?;
        Ok(TestDetail { summary, questions })
    }

    fn load_questions(&self, conn: &Connection, test_id: &str) -> Result<Vec<Question>, String> {
        let mut stmt = conn
            .prepare(
                "SELECT id, test_id, rank_order, q_type, complexity, topic, prompt,
                        options_json, correct_index, explanation, quality_score,
                        validation_status, validation_notes_json, source_excerpt
                 FROM questions WHERE test_id = ?1 ORDER BY rank_order ASC",
            )
            .map_err(|e| e.to_string())?;
        let rows = stmt
            .query_map(params![test_id], |r| {
                let opts_str: String = r.get(7)?;
                let notes_str: String = r.get(12)?;
                Ok(Question {
                    id: r.get(0)?,
                    test_id: r.get(1)?,
                    rank_order: r.get(2)?,
                    q_type: r.get(3)?,
                    complexity: r.get(4)?,
                    topic: r.get(5)?,
                    prompt: r.get(6)?,
                    options: serde_json::from_str(&opts_str).unwrap_or_default(),
                    correct_index: r.get(8)?,
                    explanation: r.get(9)?,
                    quality_score: r.get(10)?,
                    validation_status: r.get(11)?,
                    validation_notes: serde_json::from_str(&notes_str).unwrap_or_default(),
                    source_excerpt: r.get(13)?,
                })
            })
            .map_err(|e| e.to_string())?;
        let mut out = Vec::new();
        for item in rows {
            out.push(item.map_err(|e| e.to_string())?);
        }
        Ok(out)
    }

    pub fn update_test_status(&self, test_id: &str, status: &str) -> Result<(), String> {
        let normalized = if status == "published" { "published" } else { "draft" };
        let conn = self.conn()?;
        conn.execute(
            "UPDATE tests SET status = ?1 WHERE id = ?2",
            params![normalized, test_id],
        )
        .map_err(|e| e.to_string())?;
        Ok(())
    }

    pub fn delete_test(&self, test_id: &str) -> Result<(), String> {
        let conn = self.conn()?;
        conn.execute("DELETE FROM tests WHERE id = ?1", params![test_id])
            .map_err(|e| e.to_string())?;
        Ok(())
    }

    pub fn update_question(&self, req: UpdateQuestionRequest) -> Result<Question, String> {
        let conn = self.conn()?;
        if req.options.len() != 4 {
            return Err("Each question must have exactly 4 options.".into());
        }
        let q_type = if req.q_type == "definition" { "definition" } else { "scenario" };
        let complexity = match req.complexity.as_str() {
            "low" | "medium" | "high" => req.complexity.as_str(),
            _ => "medium",
        };
        let options_json = serde_json::to_string(&req.options).map_err(|e| e.to_string())?;
        conn.execute(
            "UPDATE questions
             SET q_type = ?1, complexity = ?2, topic = ?3, prompt = ?4,
                 options_json = ?5, correct_index = ?6, explanation = ?7,
                 validation_status = 'valid'
             WHERE id = ?8",
            params![
                q_type,
                complexity,
                req.topic.trim(),
                req.prompt.trim(),
                options_json,
                req.correct_index.clamp(0, 3),
                req.explanation.trim(),
                req.id
            ],
        )
        .map_err(|e| e.to_string())?;

        let test_id: String = conn
            .query_row("SELECT test_id FROM questions WHERE id = ?1", params![req.id], |r| r.get(0))
            .map_err(|e| e.to_string())?;

        self.recompute_test_stats(&conn, &test_id)?;

        let questions = self.load_questions(&conn, &test_id)?;
        questions
            .into_iter()
            .find(|q| q.id == req.id)
            .ok_or_else(|| "Question not found after update.".into())
    }

    pub fn delete_question(&self, question_id: &str) -> Result<(), String> {
        let conn = self.conn()?;
        let test_id: String = conn
            .query_row("SELECT test_id FROM questions WHERE id = ?1", params![question_id], |r| r.get(0))
            .map_err(|_| "Question not found.".to_string())?;
        conn.execute("DELETE FROM questions WHERE id = ?1", params![question_id])
            .map_err(|e| e.to_string())?;
        self.recompute_test_stats(&conn, &test_id)?;
        Ok(())
    }

    pub fn get_question_regen_context(
        &self,
        question_id: &str,
    ) -> Result<(String, String, String, String, Question), String> {
        let conn = self.conn()?;
        let row: (String, String, String, String) = conn
            .query_row(
                "SELECT t.id, t.source_text, t.source_filename, t.exam_style
                 FROM questions q
                 JOIN tests t ON t.id = q.test_id
                 WHERE q.id = ?1",
                params![question_id],
                |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?, r.get(3)?)),
            )
            .map_err(|_| "Question not found.".to_string())?;
        let questions = self.load_questions(&conn, &row.0)?;
        let q = questions
            .into_iter()
            .find(|item| item.id == question_id)
            .ok_or_else(|| "Question not found.".to_string())?;
        Ok((row.0, row.1, row.2, row.3, q))
    }

    pub fn replace_question_and_rerank(
        &self,
        test_id: &str,
        question_id: &str,
        replacement: &Question,
        source_text: &str,
        engine_used: &str,
    ) -> Result<TestDetail, String> {
        let mut conn = self.conn()?;
        let tx = conn.transaction().map_err(|e| e.to_string())?;

        let opts_json = serde_json::to_string(&replacement.options).map_err(|e| e.to_string())?;
        tx.execute(
            "UPDATE questions
             SET q_type = ?1, complexity = ?2, topic = ?3, prompt = ?4,
                 options_json = ?5, correct_index = ?6, explanation = ?7,
                 source_excerpt = ?8
             WHERE id = ?9",
            params![
                replacement.q_type,
                replacement.complexity,
                replacement.topic,
                replacement.prompt,
                opts_json,
                replacement.correct_index.clamp(0, 3),
                replacement.explanation,
                replacement.source_excerpt,
                question_id
            ],
        )
        .map_err(|e| e.to_string())?;

        let mut all_q = self.load_questions(&tx, test_id)?;
        crate::ai_engine::validate_and_rank(&mut all_q, source_text, engine_used);

        for q in &all_q {
            let notes_json = serde_json::to_string(&q.validation_notes).map_err(|e| e.to_string())?;
            tx.execute(
                "UPDATE questions
                 SET rank_order = ?1, quality_score = ?2, validation_status = ?3, validation_notes_json = ?4
                 WHERE id = ?5",
                params![
                    q.rank_order,
                    q.quality_score,
                    q.validation_status,
                    notes_json,
                    q.id
                ],
            )
            .map_err(|e| e.to_string())?;
        }

        let avg = if all_q.is_empty() {
            0.0
        } else {
            all_q.iter().map(|q| q.quality_score).sum::<f64>() / all_q.len() as f64
        };
        tx.execute(
            "UPDATE tests SET avg_quality_score = ?1 WHERE id = ?2",
            params![avg, test_id],
        )
        .map_err(|e| e.to_string())?;

        tx.commit().map_err(|e| e.to_string())?;
        self.get_test_detail(test_id)
    }

    fn recompute_test_stats(&self, conn: &Connection, test_id: &str) -> Result<(), String> {
        let questions = self.load_questions(conn, test_id)?;
        let count = questions.len() as i32;
        let sc = questions.iter().filter(|q| q.q_type == "scenario").count() as i32;
        let dc = questions.iter().filter(|q| q.q_type == "definition").count() as i32;
        let avg = if count == 0 {
            0.0
        } else {
            questions.iter().map(|q| q.quality_score).sum::<f64>() / count as f64
        };
        conn.execute(
            "UPDATE tests SET question_count = ?1, scenario_count = ?2, definition_count = ?3, avg_quality_score = ?4 WHERE id = ?5",
            params![count, sc, dc, avg, test_id],
        )
        .map_err(|e| e.to_string())?;
        Ok(())
    }

    // ---- Attempts & Results ----

    pub fn submit_attempt(&self, req: SubmitAttemptRequest) -> Result<AttemptDetail, String> {
        let mut conn = self.conn()?;
        let tx = conn.transaction().map_err(|e| e.to_string())?;

        let passing_score: f64 = tx
            .query_row("SELECT passing_score FROM tests WHERE id = ?1", params![req.test_id], |r| r.get(0))
            .map_err(|_| "Test not found.".to_string())?;

        let mut stmt = tx
            .prepare(
                "SELECT id, q_type, correct_index FROM questions WHERE test_id = ?1 ORDER BY rank_order ASC",
            )
            .map_err(|e| e.to_string())?;
        let q_meta: Vec<(String, String, i32)> = stmt
            .query_map(params![req.test_id], |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?)))
            .map_err(|e| e.to_string())?
            .collect::<SqlResult<Vec<_>>>()
            .map_err(|e| e.to_string())?;
        drop(stmt);

        let mut total_questions = 0;
        let mut correct_count = 0;
        let mut scenario_total = 0;
        let mut scenario_correct = 0;
        let mut definition_total = 0;
        let mut definition_correct = 0;

        let attempt_id = format!("att-{}", Uuid::new_v4().simple());
        let now = Utc::now().to_rfc3339();

        let mut answer_rows = Vec::new();
        for (qid, q_type, correct_idx) in q_meta {
            total_questions += 1;
            let submitted = req.answers.iter().find(|a| a.question_id == qid);
            let selected = submitted.and_then(|a| a.selected_index);
            let flagged = submitted.map(|a| a.flagged).unwrap_or(false);
            let is_correct = selected == Some(correct_idx);

            if is_correct {
                correct_count += 1;
            }
            if q_type == "scenario" {
                scenario_total += 1;
                if is_correct {
                    scenario_correct += 1;
                }
            } else {
                definition_total += 1;
                if is_correct {
                    definition_correct += 1;
                }
            }
            answer_rows.push((qid, selected, is_correct, flagged));
        }

        let score_percent = if total_questions == 0 {
            0.0
        } else {
            (correct_count as f64 / total_questions as f64) * 100.0
        };
        let passed = score_percent >= passing_score;

        tx.execute(
            "INSERT INTO attempts (
                id, test_id, user_id, total_questions, correct_count, score_percent,
                passed, scenario_correct, scenario_total, definition_correct, definition_total,
                duration_seconds, submitted_at
            ) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12, ?13)",
            params![
                attempt_id,
                req.test_id,
                req.user_id,
                total_questions,
                correct_count,
                score_percent,
                if passed { 1 } else { 0 },
                scenario_correct,
                scenario_total,
                definition_correct,
                definition_total,
                req.duration_seconds.max(0),
                now
            ],
        )
        .map_err(|e| e.to_string())?;

        for (qid, selected, is_correct, flagged) in answer_rows {
            tx.execute(
                "INSERT INTO attempt_answers (id, attempt_id, question_id, selected_index, is_correct, flagged)
                 VALUES (?1, ?2, ?3, ?4, ?5, ?6)",
                params![
                    Uuid::new_v4().to_string(),
                    attempt_id,
                    qid,
                    selected,
                    if is_correct { 1 } else { 0 },
                    if flagged { 1 } else { 0 }
                ],
            )
            .map_err(|e| e.to_string())?;
        }

        tx.execute(
            "DELETE FROM in_progress_attempts WHERE user_id = ?1 AND test_id = ?2",
            params![req.user_id, req.test_id],
        )
        .map_err(|e| e.to_string())?;

        tx.commit().map_err(|e| e.to_string())?;
        self.get_attempt_detail(&attempt_id)
    }

    // ---- In-Progress Exam Autosave ----

    pub fn save_exam_progress(
        &self,
        user_id: &str,
        req: &SaveExamProgressRequest,
    ) -> Result<InProgressAttempt, String> {
        let conn = self.conn()?;
        let now = Utc::now().to_rfc3339();
        conn.execute(
            "INSERT INTO in_progress_attempts (
                user_id, test_id, current_index, remaining_seconds,
                answers_json, flagged_json, updated_at
            ) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7)
            ON CONFLICT(user_id, test_id) DO UPDATE SET
                current_index = excluded.current_index,
                remaining_seconds = excluded.remaining_seconds,
                answers_json = excluded.answers_json,
                flagged_json = excluded.flagged_json,
                updated_at = excluded.updated_at",
            params![
                user_id,
                req.test_id,
                req.current_index.max(0),
                req.remaining_seconds.max(0),
                req.answers_json,
                req.flagged_json,
                now
            ],
        )
        .map_err(|e| e.to_string())?;

        self.get_exam_progress(user_id, &req.test_id)?
            .ok_or_else(|| "Failed to load saved progress.".into())
    }

    pub fn get_exam_progress(
        &self,
        user_id: &str,
        test_id: &str,
    ) -> Result<Option<InProgressAttempt>, String> {
        let conn = self.conn()?;
        let row = conn
            .query_row(
                "SELECT p.test_id, t.title, t.question_count, p.current_index,
                        p.remaining_seconds, p.answers_json, p.flagged_json, p.updated_at
                 FROM in_progress_attempts p
                 JOIN tests t ON t.id = p.test_id
                 WHERE p.user_id = ?1 AND p.test_id = ?2",
                params![user_id, test_id],
                |r| {
                    let answers_json: String = r.get(5)?;
                    let answered_count = count_json_object_keys(&answers_json);
                    Ok(InProgressAttempt {
                        test_id: r.get(0)?,
                        test_title: r.get(1)?,
                        total_questions: r.get(2)?,
                        answered_count,
                        current_index: r.get(3)?,
                        remaining_seconds: r.get(4)?,
                        answers_json,
                        flagged_json: r.get(6)?,
                        updated_at: r.get(7)?,
                    })
                },
            )
            .optional()
            .map_err(|e| e.to_string())?;
        Ok(row)
    }

    pub fn list_in_progress_attempts(
        &self,
        user_id: &str,
    ) -> Result<Vec<InProgressAttempt>, String> {
        let conn = self.conn()?;
        let mut stmt = conn
            .prepare(
                "SELECT p.test_id, t.title, t.question_count, p.current_index,
                        p.remaining_seconds, p.answers_json, p.flagged_json, p.updated_at
                 FROM in_progress_attempts p
                 JOIN tests t ON t.id = p.test_id
                 WHERE p.user_id = ?1
                 ORDER BY p.updated_at DESC",
            )
            .map_err(|e| e.to_string())?;
        let rows = stmt
            .query_map(params![user_id], |r| {
                let answers_json: String = r.get(5)?;
                let answered_count = count_json_object_keys(&answers_json);
                Ok(InProgressAttempt {
                    test_id: r.get(0)?,
                    test_title: r.get(1)?,
                    total_questions: r.get(2)?,
                    answered_count,
                    current_index: r.get(3)?,
                    remaining_seconds: r.get(4)?,
                    answers_json,
                    flagged_json: r.get(6)?,
                    updated_at: r.get(7)?,
                })
            })
            .map_err(|e| e.to_string())?;
        let mut out = Vec::new();
        for item in rows {
            out.push(item.map_err(|e| e.to_string())?);
        }
        Ok(out)
    }

    pub fn discard_exam_progress(&self, user_id: &str, test_id: &str) -> Result<(), String> {
        let conn = self.conn()?;
        conn.execute(
            "DELETE FROM in_progress_attempts WHERE user_id = ?1 AND test_id = ?2",
            params![user_id, test_id],
        )
        .map_err(|e| e.to_string())?;
        Ok(())
    }

    pub fn list_attempts(&self, user_id: Option<&str>, test_id: Option<&str>) -> Result<Vec<AttemptSummary>, String> {
        let conn = self.conn()?;
        let mut stmt = conn
            .prepare(
                "SELECT a.id, a.test_id, t.title, t.exam_style, a.user_id, u.username, u.full_name,
                        a.total_questions, a.correct_count, a.score_percent, a.passed,
                        a.scenario_correct, a.scenario_total, a.definition_correct, a.definition_total,
                        a.duration_seconds, a.submitted_at
                 FROM attempts a
                 JOIN tests t ON t.id = a.test_id
                 JOIN users u ON u.id = a.user_id
                 WHERE (?1 IS NULL OR a.user_id = ?1)
                   AND (?2 IS NULL OR a.test_id = ?2)
                 ORDER BY a.submitted_at DESC",
            )
            .map_err(|e| e.to_string())?;

        let rows = stmt
            .query_map(params![user_id, test_id], |r| {
                Ok(AttemptSummary {
                    id: r.get(0)?,
                    test_id: r.get(1)?,
                    test_title: r.get(2)?,
                    exam_style: r.get(3)?,
                    user_id: r.get(4)?,
                    username: r.get(5)?,
                    user_full_name: r.get(6)?,
                    total_questions: r.get(7)?,
                    correct_count: r.get(8)?,
                    score_percent: r.get(9)?,
                    passed: r.get::<_, i32>(10)? == 1,
                    scenario_correct: r.get(11)?,
                    scenario_total: r.get(12)?,
                    definition_correct: r.get(13)?,
                    definition_total: r.get(14)?,
                    duration_seconds: r.get(15)?,
                    submitted_at: r.get(16)?,
                })
            })
            .map_err(|e| e.to_string())?;

        let mut out = Vec::new();
        for item in rows {
            out.push(item.map_err(|e| e.to_string())?);
        }
        Ok(out)
    }

    pub fn get_attempt_detail(&self, attempt_id: &str) -> Result<AttemptDetail, String> {
        let conn = self.conn()?;
        let summary = conn
            .query_row(
                "SELECT a.id, a.test_id, t.title, t.exam_style, a.user_id, u.username, u.full_name,
                        a.total_questions, a.correct_count, a.score_percent, a.passed,
                        a.scenario_correct, a.scenario_total, a.definition_correct, a.definition_total,
                        a.duration_seconds, a.submitted_at
                 FROM attempts a
                 JOIN tests t ON t.id = a.test_id
                 JOIN users u ON u.id = a.user_id
                 WHERE a.id = ?1",
                params![attempt_id],
                |r| {
                    Ok(AttemptSummary {
                        id: r.get(0)?,
                        test_id: r.get(1)?,
                        test_title: r.get(2)?,
                        exam_style: r.get(3)?,
                        user_id: r.get(4)?,
                        username: r.get(5)?,
                        user_full_name: r.get(6)?,
                        total_questions: r.get(7)?,
                        correct_count: r.get(8)?,
                        score_percent: r.get(9)?,
                        passed: r.get::<_, i32>(10)? == 1,
                        scenario_correct: r.get(11)?,
                        scenario_total: r.get(12)?,
                        definition_correct: r.get(13)?,
                        definition_total: r.get(14)?,
                        duration_seconds: r.get(15)?,
                        submitted_at: r.get(16)?,
                    })
                },
            )
            .map_err(|e| format!("Attempt not found: {}", e))?;

        let mut stmt = conn
            .prepare(
                "SELECT q.id, q.test_id, q.rank_order, q.q_type, q.complexity, q.topic, q.prompt,
                        q.options_json, q.correct_index, q.explanation, q.quality_score,
                        q.validation_status, q.validation_notes_json, q.source_excerpt,
                        aa.selected_index, aa.is_correct, aa.flagged
                 FROM attempt_answers aa
                 JOIN questions q ON q.id = aa.question_id
                 WHERE aa.attempt_id = ?1
                 ORDER BY q.rank_order ASC",
            )
            .map_err(|e| e.to_string())?;

        let rows = stmt
            .query_map(params![attempt_id], |r| {
                let opts_str: String = r.get(7)?;
                let notes_str: String = r.get(12)?;
                let q = Question {
                    id: r.get(0)?,
                    test_id: r.get(1)?,
                    rank_order: r.get(2)?,
                    q_type: r.get(3)?,
                    complexity: r.get(4)?,
                    topic: r.get(5)?,
                    prompt: r.get(6)?,
                    options: serde_json::from_str(&opts_str).unwrap_or_default(),
                    correct_index: r.get(8)?,
                    explanation: r.get(9)?,
                    quality_score: r.get(10)?,
                    validation_status: r.get(11)?,
                    validation_notes: serde_json::from_str(&notes_str).unwrap_or_default(),
                    source_excerpt: r.get(13)?,
                };
                Ok(AttemptAnswerDetail {
                    question: q,
                    selected_index: r.get(14)?,
                    is_correct: r.get::<_, i32>(15)? == 1,
                    flagged: r.get::<_, i32>(16)? == 1,
                })
            })
            .map_err(|e| e.to_string())?;

        let mut answers = Vec::new();
        for item in rows {
            answers.push(item.map_err(|e| e.to_string())?);
        }
        Ok(AttemptDetail { summary, answers })
    }

    // ---- Leaderboard & Dashboard ----

    pub fn get_leaderboard(&self, test_id: Option<&str>) -> Result<Vec<LeaderboardEntry>, String> {
        let conn = self.conn()?;
        let mut stmt = conn
            .prepare(
                "SELECT u.id, u.username, u.full_name,
                        COUNT(a.id) as tests_taken,
                        SUM(a.passed) as passed_count,
                        AVG(a.score_percent) as avg_score,
                        MAX(a.score_percent) as best_score,
                        CASE WHEN SUM(a.scenario_total) > 0
                             THEN (CAST(SUM(a.scenario_correct) AS REAL) / SUM(a.scenario_total)) * 100.0
                             ELSE 0.0 END as sc_acc,
                        CASE WHEN SUM(a.definition_total) > 0
                             THEN (CAST(SUM(a.definition_correct) AS REAL) / SUM(a.definition_total)) * 100.0
                             ELSE 0.0 END as def_acc,
                        CAST(AVG(a.duration_seconds) AS INTEGER) as avg_dur,
                        MAX(a.submitted_at) as last_at
                 FROM attempts a
                 JOIN users u ON u.id = a.user_id
                 WHERE (?1 IS NULL OR a.test_id = ?1)
                 GROUP BY u.id, u.username, u.full_name
                 ORDER BY avg_score DESC, best_score DESC, avg_dur ASC",
            )
            .map_err(|e| e.to_string())?;

        let rows = stmt
            .query_map(params![test_id], |r| {
                Ok(LeaderboardEntry {
                    rank: 0,
                    user_id: r.get(0)?,
                    username: r.get(1)?,
                    full_name: r.get(2)?,
                    tests_taken: r.get(3)?,
                    passed_count: r.get(4)?,
                    avg_score: r.get(5)?,
                    best_score: r.get(6)?,
                    scenario_accuracy: r.get(7)?,
                    definition_accuracy: r.get(8)?,
                    avg_duration_seconds: r.get(9)?,
                    last_attempt_at: r.get(10)?,
                })
            })
            .map_err(|e| e.to_string())?;

        let mut out = Vec::new();
        for (idx, item) in rows.enumerate() {
            let mut entry = item.map_err(|e| e.to_string())?;
            entry.rank = (idx + 1) as i32;
            out.push(entry);
        }
        Ok(out)
    }

    pub fn get_dashboard_stats(&self) -> Result<DashboardStats, String> {
        let conn = self.conn()?;
        let total_users: i32 = conn.query_row("SELECT COUNT(*) FROM users", [], |r| r.get(0)).unwrap_or(0);
        let total_tests: i32 = conn.query_row("SELECT COUNT(*) FROM tests", [], |r| r.get(0)).unwrap_or(0);
        let published_tests: i32 = conn.query_row("SELECT COUNT(*) FROM tests WHERE status = 'published'", [], |r| r.get(0)).unwrap_or(0);
        let total_questions: i32 = conn.query_row("SELECT COUNT(*) FROM questions", [], |r| r.get(0)).unwrap_or(0);
        let total_attempts: i32 = conn.query_row("SELECT COUNT(*) FROM attempts", [], |r| r.get(0)).unwrap_or(0);
        let avg_pass_rate: f64 = conn
            .query_row("SELECT COALESCE(AVG(passed) * 100.0, 0.0) FROM attempts", [], |r| r.get(0))
            .unwrap_or(0.0);
        let avg_score: f64 = conn
            .query_row("SELECT COALESCE(AVG(score_percent), 0.0) FROM attempts", [], |r| r.get(0))
            .unwrap_or(0.0);
        let avg_question_quality: f64 = conn
            .query_row("SELECT COALESCE(AVG(quality_score), 0.0) FROM questions", [], |r| r.get(0))
            .unwrap_or(0.0);

        Ok(DashboardStats {
            total_users,
            total_tests,
            published_tests,
            total_questions,
            total_attempts,
            avg_pass_rate,
            avg_score,
            avg_question_quality,
        })
    }

    // ---- Settings ----

    pub fn get_settings(&self) -> Result<AppSettings, String> {
        let conn = self.conn()?;
        let get_val = |key: &str, default: &str| -> String {
            conn.query_row("SELECT value FROM settings WHERE key = ?1", params![key], |r| r.get(0))
                .optional()
                .ok()
                .flatten()
                .unwrap_or_else(|| default.to_string())
        };

        // One-time migration: move any legacy plaintext API key from SQLite into the OS keyring.
        let legacy_key = get_val("api_key", "");
        let api_key = if !legacy_key.trim().is_empty() {
            if secrets::save_api_key(&legacy_key).is_ok() {
                let _ = conn.execute(
                    "UPDATE settings SET value = '' WHERE key = 'api_key'",
                    [],
                );
                legacy_key
            } else {
                legacy_key
            }
        } else {
            secrets::load_api_key().unwrap_or_default()
        };

        Ok(AppSettings {
            ai_provider: get_val("ai_provider", "local"),
            api_base_url: get_val("api_base_url", "https://api.openai.com/v1"),
            api_key,
            model_name: get_val("model_name", "gpt-4o-mini"),
            default_passing_score: get_val("default_passing_score", "70").parse().unwrap_or(70.0),
            db_path: self.path.to_string_lossy().to_string(),
        })
    }

    pub fn save_settings(&self, s: &AppSettings) -> Result<AppSettings, String> {
        let conn = self.conn()?;
        let pairs = [
            ("ai_provider", s.ai_provider.as_str()),
            ("api_base_url", s.api_base_url.as_str()),
            ("model_name", s.model_name.as_str()),
        ];
        for (k, v) in pairs {
            conn.execute(
                "INSERT INTO settings (key, value) VALUES (?1, ?2)
                 ON CONFLICT(key) DO UPDATE SET value = excluded.value",
                params![k, v],
            )
            .map_err(|e| e.to_string())?;
        }
        // Store API key in the OS credential store rather than plaintext SQLite.
        secrets::save_api_key(&s.api_key)?;
        conn.execute(
            "INSERT INTO settings (key, value) VALUES ('api_key', '')
             ON CONFLICT(key) DO UPDATE SET value = ''",
            [],
        )
        .map_err(|e| e.to_string())?;
        let pass_str = format!("{}", s.default_passing_score.clamp(1.0, 100.0));
        conn.execute(
            "INSERT INTO settings (key, value) VALUES ('default_passing_score', ?1)
             ON CONFLICT(key) DO UPDATE SET value = excluded.value",
            params![pass_str],
        )
        .map_err(|e| e.to_string())?;
        self.get_settings()
    }

    // ---- Backup & Restore ----

    pub fn backups_dir(&self) -> PathBuf {
        let parent = self
            .path
            .parent()
            .map(|p| p.to_path_buf())
            .unwrap_or_else(|| PathBuf::from("."));
        parent.join("backups")
    }

    pub fn create_db_backup(&self, prefix: &str) -> Result<BackupInfo, String> {
        let dir = self.backups_dir();
        std::fs::create_dir_all(&dir)
            .map_err(|e| format!("Failed to create backup directory: {}", e))?;

        let safe_prefix: String = prefix
            .chars()
            .filter(|c| c.is_ascii_alphanumeric() || *c == '_' || *c == '-')
            .collect();
        let stamp = Utc::now().format("%Y%m%d_%H%M%S_%3f");
        let file_name = format!("{}_{}.db", safe_prefix, stamp);
        let dest = dir.join(&file_name);

        let conn = self.conn()?;
        // Online, transactionally consistent SQLite backup
        let dest_str = dest.to_string_lossy().replace('\'', "''");
        conn.execute_batch(&format!("VACUUM INTO '{}';", dest_str))
            .map_err(|e| format!("SQLite backup failed: {}", e))?;

        let meta = std::fs::metadata(&dest).map_err(|e| e.to_string())?;
        Ok(BackupInfo {
            file_name,
            path: dest.to_string_lossy().to_string(),
            size_bytes: meta.len(),
            created_at: Utc::now().to_rfc3339(),
        })
    }

    pub fn list_db_backups(&self) -> Result<Vec<BackupInfo>, String> {
        let dir = self.backups_dir();
        if !dir.exists() {
            return Ok(Vec::new());
        }
        let mut out = Vec::new();
        for entry in std::fs::read_dir(&dir).map_err(|e| e.to_string())? {
            let entry = entry.map_err(|e| e.to_string())?;
            let path = entry.path();
            if path.extension().and_then(|s| s.to_str()) != Some("db") {
                continue;
            }
            let Some(file_name) = path.file_name().and_then(|s| s.to_str()).map(|s| s.to_string())
            else {
                continue;
            };
            let meta = entry.metadata().map_err(|e| e.to_string())?;
            let created_at = meta
                .modified()
                .ok()
                .map(|t| chrono::DateTime::<Utc>::from(t).to_rfc3339())
                .unwrap_or_else(|| Utc::now().to_rfc3339());
            out.push(BackupInfo {
                file_name,
                path: path.to_string_lossy().to_string(),
                size_bytes: meta.len(),
                created_at,
            });
        }
        out.sort_by(|a, b| b.file_name.cmp(&a.file_name));
        Ok(out)
    }

    pub fn restore_db_backup(&self, file_name: &str) -> Result<BackupInfo, String> {
        // Guard strictly against path traversal
        if file_name.contains('/')
            || file_name.contains('\\')
            || file_name.contains("..")
            || !file_name.ends_with(".db")
        {
            return Err("Invalid backup file name.".into());
        }

        let backup_path = self.backups_dir().join(file_name);
        if !backup_path.is_file() {
            return Err("Backup file not found.".into());
        }

        // Validate that the backup is a readable SQLite DB containing the users table
        {
            let check_conn = Connection::open(&backup_path)
                .map_err(|e| format!("Backup is not a valid SQLite database: {}", e))?;
            let integrity: String = check_conn
                .query_row("PRAGMA quick_check", [], |r| r.get(0))
                .map_err(|e| format!("Backup integrity check failed: {}", e))?;
            if integrity.to_lowercase() != "ok" {
                return Err(format!("Backup integrity check failed: {}", integrity));
            }
            let users_table: i64 = check_conn
                .query_row(
                    "SELECT COUNT(*) FROM sqlite_master WHERE type='table' AND name='users'",
                    [],
                    |r| r.get(0),
                )
                .map_err(|e| e.to_string())?;
            if users_table == 0 {
                return Err("Backup database is missing required ExamForge tables.".into());
            }
        }

        // Create a safety backup of the current live DB before overwriting
        let safety = self.create_db_backup("pre_restore")?;

        // Checkpoint WAL and remove stale sidecars before replacing live DB file
        if let Ok(conn) = self.conn() {
            let _ = conn.execute_batch("PRAGMA wal_checkpoint(TRUNCATE);");
        }
        let wal = self.path.with_extension("db-wal");
        let shm = self.path.with_extension("db-shm");
        let _ = std::fs::remove_file(&wal);
        let _ = std::fs::remove_file(&shm);

        std::fs::copy(&backup_path, &self.path)
            .map_err(|e| format!("Failed to restore backup: {}", e))?;

        // Ensure restored DB is upgraded to current schema version
        let conn = self.conn()?;
        self.init_schema(&conn)?;
        self.run_migrations(&conn)?;

        Ok(safety)
    }
}

fn count_json_object_keys(json_str: &str) -> i32 {
    serde_json::from_str::<serde_json::Value>(json_str)
        .ok()
        .and_then(|v| v.as_object().map(|m| m.len() as i32))
        .unwrap_or(0)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn temp_db_path(name: &str) -> PathBuf {
        std::env::temp_dir().join(format!("examforge_test_{}_{}.db", name, Uuid::new_v4().simple()))
    }

    #[test]
    fn fresh_db_migrates_and_requires_default_admin_password_change() {
        let path = temp_db_path("migrate");
        let db = Database::open(path.clone()).expect("open db");

        let conn = db.conn().unwrap();
        let ver: i32 = conn.query_row("PRAGMA user_version", [], |r| r.get(0)).unwrap();
        assert_eq!(ver, CURRENT_SCHEMA_VERSION);

        let admin = db.login("admin", "admin123").expect("admin login");
        assert!(admin.must_change_password);

        let alice = db.login("alice", "pass123").expect("alice login");
        assert!(!alice.must_change_password);

        // Reject wrong current password, too-short, or unchanged password
        assert!(db.change_own_password(&admin.id, "wrong", "StrongPass99!").is_err());
        assert!(db.change_own_password(&admin.id, "admin123", "short").is_err());
        assert!(db.change_own_password(&admin.id, "admin123", "admin123").is_err());

        // Valid change clears must_change_password and works on subsequent login
        let updated = db
            .change_own_password(&admin.id, "admin123", "StrongPass99!")
            .expect("change password");
        assert!(!updated.must_change_password);
        assert!(db.login("admin", "admin123").is_err());
        assert!(!db.login("admin", "StrongPass99!").unwrap().must_change_password);

        let _ = std::fs::remove_file(path);
    }

    #[test]
    fn autosave_progress_and_cleanup_on_submit() {
        let path = temp_db_path("autosave");
        let db = Database::open(path.clone()).expect("open db");
        let alice = db.login("alice", "pass123").expect("alice login");

        let saved = db
            .save_exam_progress(
                &alice.id,
                &SaveExamProgressRequest {
                    test_id: "tst-aws-saa-sample".to_string(),
                    current_index: 3,
                    remaining_seconds: 812,
                    answers_json: r#"{"q-seed-01":0,"q-seed-02":1}"#.to_string(),
                    flagged_json: r#"{"q-seed-02":true}"#.to_string(),
                },
            )
            .expect("save progress");
        assert_eq!(saved.current_index, 3);
        assert_eq!(saved.answered_count, 2);
        assert_eq!(saved.remaining_seconds, 812);

        let list = db.list_in_progress_attempts(&alice.id).expect("list progress");
        assert_eq!(list.len(), 1);

        // Submitting clears in-progress record automatically
        db.submit_attempt(SubmitAttemptRequest {
            test_id: "tst-aws-saa-sample".to_string(),
            user_id: alice.id.clone(),
            duration_seconds: 300,
            answers: vec![],
        })
        .expect("submit attempt");
        assert!(db
            .get_exam_progress(&alice.id, "tst-aws-saa-sample")
            .unwrap()
            .is_none());

        let _ = std::fs::remove_file(path);
    }

    #[test]
    fn backup_list_and_restore_guard() {
        let dir = std::env::temp_dir().join(format!("examforge_bktest_{}", Uuid::new_v4().simple()));
        let path = dir.join("examforge.db");
        let db = Database::open(path.clone()).expect("open db");

        let bk = db.create_db_backup("examforge_backup").expect("create backup");
        assert!(bk.size_bytes > 0);
        let backups = db.list_db_backups().expect("list backups");
        assert_eq!(backups.len(), 1);
        assert_eq!(backups[0].file_name, bk.file_name);

        // Path traversal must be rejected
        assert!(db.restore_db_backup("../evil.db").is_err());
        assert!(db.restore_db_backup("not_a_db.txt").is_err());

        // Restore valid backup creates pre_restore safety backup
        let safety = db.restore_db_backup(&bk.file_name).expect("restore backup");
        assert!(safety.file_name.starts_with("pre_restore_"));

        let _ = std::fs::remove_dir_all(dir);
    }
}
