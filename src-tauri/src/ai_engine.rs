use crate::models::{
    AppSettings, GenerateTestRequest, Question, TestConnectionResult, ValidationSummary,
};
use serde_json::{json, Value};
use std::collections::{HashMap, HashSet};
use std::time::{Duration, Instant};

const STOP_WORDS: &[&str] = &[
    "the", "and", "for", "that", "with", "this", "from", "are", "was", "were", "will", "would",
    "could", "should", "have", "has", "had", "not", "but", "can", "into", "about", "which", "when",
    "what", "where", "your", "their", "them", "they", "then", "than", "also", "more", "most",
    "such", "some", "each", "only", "over", "under", "after", "before", "between", "through",
    "during", "using", "used", "uses", "being", "been", "both", "very", "just", "make", "makes",
    "must", "need", "needs", "shall", "these", "those", "there", "here", "does", "done", "upon",
    "well", "like", "while", "within", "without", "across", "allows", "allow", "provides",
    "provide", "supports", "support", "system", "systems", "service", "services", "application",
    "applications", "data", "time", "based", "level", "first", "second", "other", "another",
];

pub async fn generate_and_rank_questions(
    req: &GenerateTestRequest,
    settings: &AppSettings,
) -> Result<(Vec<Question>, ValidationSummary), String> {
    let total = match req.question_count {
        10 | 30 | 50 => req.question_count,
        n => n.clamp(5, 60),
    };

    // Enforce strict 70% scenario-based / 30% definition & abbreviation split
    let target_scenario = ((total as f64) * 0.7).round() as i32;
    let target_definition = total - target_scenario;

    let mut fallback_reason: Option<String> = None;

    let (mut questions, engine_used) = match settings.ai_provider.as_str() {
        "openai" => {
            if settings.api_key.trim().is_empty() {
                fallback_reason = Some(
                    "OpenAI provider is selected, but no API key is configured in OS Keyring."
                        .to_string(),
                );
                let qs = generate_local_exam(req, target_scenario, target_definition, 0);
                (qs, "Local Exam Synthesizer (API fallback)".to_string())
            } else {
                match generate_chunked_openai(req, settings, total, target_scenario, target_definition).await {
                    Ok((qs, partial_err)) if !qs.is_empty() => {
                        if let Some(err) = partial_err {
                            fallback_reason = Some(err);
                        }
                        (qs, format!("AI ({})", settings.model_name))
                    }
                    Ok((_, partial_err)) => {
                        fallback_reason = Some(
                            partial_err.unwrap_or_else(|| {
                                "OpenAI returned zero valid questions.".to_string()
                            }),
                        );
                        let qs = generate_local_exam(req, target_scenario, target_definition, 0);
                        (qs, "Local Exam Synthesizer (API fallback)".to_string())
                    }
                    Err(e) => {
                        fallback_reason = Some(e);
                        let qs = generate_local_exam(req, target_scenario, target_definition, 0);
                        (qs, "Local Exam Synthesizer (API fallback)".to_string())
                    }
                }
            }
        }
        "gemini" => {
            if settings.api_key.trim().is_empty() {
                fallback_reason = Some(
                    "Gemini provider is selected, but no API key is configured in OS Keyring."
                        .to_string(),
                );
                let qs = generate_local_exam(req, target_scenario, target_definition, 0);
                (qs, "Local Exam Synthesizer (Gemini fallback)".to_string())
            } else {
                match generate_chunked_gemini(req, settings, total, target_scenario, target_definition).await {
                    Ok((qs, partial_err)) if !qs.is_empty() => {
                        if let Some(err) = partial_err {
                            fallback_reason = Some(err);
                        }
                        (qs, format!("Gemini ({})", settings.model_name))
                    }
                    Ok((_, partial_err)) => {
                        fallback_reason = Some(
                            partial_err.unwrap_or_else(|| {
                                "Gemini returned zero valid questions.".to_string()
                            }),
                        );
                        let qs = generate_local_exam(req, target_scenario, target_definition, 0);
                        (qs, "Local Exam Synthesizer (Gemini fallback)".to_string())
                    }
                    Err(e) => {
                        fallback_reason = Some(e);
                        let qs = generate_local_exam(req, target_scenario, target_definition, 0);
                        (qs, "Local Exam Synthesizer (Gemini fallback)".to_string())
                    }
                }
            }
        }
        _ => {
            let qs = generate_local_exam(req, target_scenario, target_definition, 0);
            (qs, "Local Exam Synthesizer (Offline AI)".to_string())
        }
    };

    // Guarantee exact count & 70/30 distribution if an external AI slightly missed
    if questions.len() < total as usize {
        let have_sc = questions.iter().filter(|q| q.q_type == "scenario").count() as i32;
        let have_def = questions.iter().filter(|q| q.q_type == "definition").count() as i32;
        let need_sc = (target_scenario - have_sc).max(0);
        let need_def = (target_definition - have_def).max(0);
        if need_sc + need_def > 0 {
            if fallback_reason.is_none() && settings.ai_provider != "local" {
                fallback_reason = Some(format!(
                    "External AI returned {} of {} questions; filled {} remaining item(s) locally.",
                    questions.len(),
                    total,
                    need_sc + need_def
                ));
            }
            let filler = generate_local_exam(req, need_sc, need_def, questions.len());
            questions.extend(filler);
        }
    }
    questions.truncate(total as usize);

    let mut validation = validate_and_rank(&mut questions, &req.source_text, &engine_used);
    validation.fallback_reason = fallback_reason;
    Ok((questions, validation))
}

/// Splits large exam generation requests into batches of at most `max_batch` questions
/// while preserving the exact scenario/definition totals.
pub fn build_generation_batches(
    total: i32,
    scenario_target: i32,
    definition_target: i32,
    max_batch: i32,
) -> Vec<(i32, i32)> {
    let batch_cap = max_batch.max(1);
    if total <= batch_cap {
        return vec![(scenario_target, definition_target)];
    }
    let num_batches = (total + batch_cap - 1) / batch_cap;
    let mut batches = Vec::with_capacity(num_batches as usize);
    let mut rem_sc = scenario_target;
    let mut rem_def = definition_target;

    for i in 0..num_batches {
        let left = num_batches - i;
        let max_sc = rem_sc.min(batch_cap);
        let sc = if left == 1 {
            max_sc
        } else {
            (rem_sc / left).min(batch_cap)
        };
        let remaining_cap = (batch_cap - sc).max(0);
        let def = if left == 1 {
            rem_def.min(remaining_cap)
        } else {
            (rem_def / left).min(remaining_cap)
        };
        rem_sc -= sc;
        rem_def -= def;
        if sc + def > 0 {
            batches.push((sc, def));
        }
    }
    // Distribute any leftover counts without exceeding batch_cap
    for b in batches.iter_mut() {
        while rem_sc > 0 && b.0 + b.1 < batch_cap {
            b.0 += 1;
            rem_sc -= 1;
        }
        while rem_def > 0 && b.0 + b.1 < batch_cap {
            b.1 += 1;
            rem_def -= 1;
        }
    }
    batches
}

async fn generate_chunked_openai(
    req: &GenerateTestRequest,
    settings: &AppSettings,
    total: i32,
    target_scenario: i32,
    target_definition: i32,
) -> Result<(Vec<Question>, Option<String>), String> {
    let batches = build_generation_batches(total, target_scenario, target_definition, 15);
    let mut all = Vec::new();
    let mut errors = Vec::new();

    for (idx, (sc, def)) in batches.iter().enumerate() {
        let b_total = sc + def;
        match generate_via_openai(req, settings, b_total, *sc, *def).await {
            Ok(qs) => all.extend(qs),
            Err(e) => errors.push(format!("Batch {}/{}: {}", idx + 1, batches.len(), e)),
        }
    }

    if all.is_empty() && !errors.is_empty() {
        return Err(errors.join(" | "));
    }
    let partial = if errors.is_empty() {
        None
    } else {
        Some(format!(
            "Partial fallback — {}",
            errors.join(" | ")
        ))
    };
    Ok((all, partial))
}

async fn generate_chunked_gemini(
    req: &GenerateTestRequest,
    settings: &AppSettings,
    total: i32,
    target_scenario: i32,
    target_definition: i32,
) -> Result<(Vec<Question>, Option<String>), String> {
    let batches = build_generation_batches(total, target_scenario, target_definition, 15);
    let mut all = Vec::new();
    let mut errors = Vec::new();

    for (idx, (sc, def)) in batches.iter().enumerate() {
        let b_total = sc + def;
        match generate_via_gemini(req, settings, b_total, *sc, *def).await {
            Ok(qs) => all.extend(qs),
            Err(e) => errors.push(format!("Batch {}/{}: {}", idx + 1, batches.len(), e)),
        }
    }

    if all.is_empty() && !errors.is_empty() {
        return Err(errors.join(" | "));
    }
    let partial = if errors.is_empty() {
        None
    } else {
        Some(format!(
            "Partial fallback — {}",
            errors.join(" | ")
        ))
    };
    Ok((all, partial))
}

/// Tests connectivity, authentication, and model availability for the configured AI provider.
pub async fn test_connection(settings: &AppSettings) -> TestConnectionResult {
    let start = Instant::now();
    match settings.ai_provider.as_str() {
        "local" => TestConnectionResult {
            ok: true,
            provider: "local".to_string(),
            model: "Local Exam Synthesizer".to_string(),
            latency_ms: start.elapsed().as_millis() as u64,
            message: "Offline Local Exam Synthesizer is ready (no network or API key required)."
                .to_string(),
        },
        "openai" => {
            if settings.api_key.trim().is_empty() {
                return TestConnectionResult {
                    ok: false,
                    provider: "openai".to_string(),
                    model: settings.model_name.clone(),
                    latency_ms: start.elapsed().as_millis() as u64,
                    message: "No API key provided. Enter an API key before testing.".to_string(),
                };
            }
            let base = settings.api_base_url.trim_end_matches('/');
            let url = format!("{}/chat/completions", base);
            let model = if settings.model_name.trim().is_empty() {
                "gpt-4o-mini"
            } else {
                settings.model_name.trim()
            };
            let client = match reqwest::Client::builder()
                .timeout(Duration::from_secs(20))
                .build()
            {
                Ok(c) => c,
                Err(e) => {
                    return TestConnectionResult {
                        ok: false,
                        provider: "openai".to_string(),
                        model: model.to_string(),
                        latency_ms: start.elapsed().as_millis() as u64,
                        message: format!("HTTP client error: {}", e),
                    };
                }
            };
            let body = json!({
                "model": model,
                "max_tokens": 5,
                "messages": [{ "role": "user", "content": "Reply with OK" }]
            });
            match client
                .post(&url)
                .bearer_auth(settings.api_key.trim())
                .json(&body)
                .send()
                .await
            {
                Ok(resp) => {
                    let status = resp.status();
                    let latency = start.elapsed().as_millis() as u64;
                    if status.is_success() {
                        TestConnectionResult {
                            ok: true,
                            provider: "openai".to_string(),
                            model: model.to_string(),
                            latency_ms: latency,
                            message: format!("Connected successfully to {} (HTTP {}).", model, status.as_u16()),
                        }
                    } else {
                        let snippet: String = resp
                            .text()
                            .await
                            .unwrap_or_default()
                            .chars()
                            .take(180)
                            .collect();
                        TestConnectionResult {
                            ok: false,
                            provider: "openai".to_string(),
                            model: model.to_string(),
                            latency_ms: latency,
                            message: format!("HTTP {} from endpoint: {}", status.as_u16(), snippet),
                        }
                    }
                }
                Err(e) => TestConnectionResult {
                    ok: false,
                    provider: "openai".to_string(),
                    model: model.to_string(),
                    latency_ms: start.elapsed().as_millis() as u64,
                    message: format!("Connection failed: {}", e),
                },
            }
        }
        "gemini" => {
            if settings.api_key.trim().is_empty() {
                return TestConnectionResult {
                    ok: false,
                    provider: "gemini".to_string(),
                    model: settings.model_name.clone(),
                    latency_ms: start.elapsed().as_millis() as u64,
                    message: "No Gemini API key provided. Enter an API key before testing."
                        .to_string(),
                };
            }
            let model = if settings.model_name.trim().is_empty() {
                "gemini-2.0-flash"
            } else {
                settings.model_name.trim()
            };
            let url = format!(
                "https://generativelanguage.googleapis.com/v1beta/models/{}:generateContent?key={}",
                model,
                settings.api_key.trim()
            );
            let client = match reqwest::Client::builder()
                .timeout(Duration::from_secs(20))
                .build()
            {
                Ok(c) => c,
                Err(e) => {
                    return TestConnectionResult {
                        ok: false,
                        provider: "gemini".to_string(),
                        model: model.to_string(),
                        latency_ms: start.elapsed().as_millis() as u64,
                        message: format!("HTTP client error: {}", e),
                    };
                }
            };
            let body = json!({
                "contents": [{ "parts": [{ "text": "Reply with OK" }] }]
            });
            match client.post(&url).json(&body).send().await {
                Ok(resp) => {
                    let status = resp.status();
                    let latency = start.elapsed().as_millis() as u64;
                    if status.is_success() {
                        TestConnectionResult {
                            ok: true,
                            provider: "gemini".to_string(),
                            model: model.to_string(),
                            latency_ms: latency,
                            message: format!("Connected successfully to Gemini {} (HTTP {}).", model, status.as_u16()),
                        }
                    } else {
                        let snippet: String = resp
                            .text()
                            .await
                            .unwrap_or_default()
                            .chars()
                            .take(180)
                            .collect();
                        TestConnectionResult {
                            ok: false,
                            provider: "gemini".to_string(),
                            model: model.to_string(),
                            latency_ms: latency,
                            message: format!("HTTP {} from Gemini: {}", status.as_u16(), snippet),
                        }
                    }
                }
                Err(e) => TestConnectionResult {
                    ok: false,
                    provider: "gemini".to_string(),
                    model: model.to_string(),
                    latency_ms: start.elapsed().as_millis() as u64,
                    message: format!("Connection failed: {}", e),
                },
            }
        }
        other => TestConnectionResult {
            ok: false,
            provider: other.to_string(),
            model: settings.model_name.clone(),
            latency_ms: start.elapsed().as_millis() as u64,
            message: format!("Unknown AI provider: {}", other),
        },
    }
}

/// Regenerates a single replacement question preserving its type and complexity.
pub async fn regenerate_single_question(
    source_text: &str,
    source_filename: &str,
    exam_style: &str,
    previous: &Question,
    settings: &AppSettings,
) -> (Question, String, Option<String>) {
    let sc = if previous.q_type == "scenario" { 1 } else { 0 };
    let def = 1 - sc;
    let req = GenerateTestRequest {
        title: previous.topic.clone(),
        description: String::new(),
        source_filename: source_filename.to_string(),
        source_type: "txt".to_string(),
        source_text: source_text.to_string(),
        exam_style: exam_style.to_string(),
        question_count: 1,
        complexity: previous.complexity.clone(),
        time_limit_minutes: 5,
        passing_score: 70.0,
        created_by: String::new(),
    };

    let mut fallback_reason: Option<String> = None;

    if settings.ai_provider == "openai" && !settings.api_key.trim().is_empty() {
        match generate_via_openai(&req, settings, 1, sc, def).await {
            Ok(mut qs) if !qs.is_empty() => {
                let q = qs.remove(0);
                return (q, format!("AI ({})", settings.model_name), None);
            }
            Ok(_) => {
                fallback_reason = Some("OpenAI returned zero questions on regeneration.".to_string());
            }
            Err(e) => fallback_reason = Some(e),
        }
    } else if settings.ai_provider == "gemini" && !settings.api_key.trim().is_empty() {
        match generate_via_gemini(&req, settings, 1, sc, def).await {
            Ok(mut qs) if !qs.is_empty() => {
                let q = qs.remove(0);
                return (q, format!("Gemini ({})", settings.model_name), None);
            }
            Ok(_) => {
                fallback_reason = Some("Gemini returned zero questions on regeneration.".to_string());
            }
            Err(e) => fallback_reason = Some(e),
        }
    } else if settings.ai_provider != "local" {
        fallback_reason = Some(format!(
            "{} provider is selected, but no API key is configured in OS Keyring.",
            settings.ai_provider
        ));
    }

    // Offset seed so the local synthesizer chooses a different sentence/frame than rank_order
    let offset = (previous.rank_order.max(0) as usize) + 3;
    let mut qs = generate_local_exam(&req, sc, def, offset);
    let replacement = qs.remove(0);
    let engine = if fallback_reason.is_some() {
        "Local Exam Synthesizer (API fallback)".to_string()
    } else {
        "Local Exam Synthesizer (Offline AI)".to_string()
    };
    (replacement, engine, fallback_reason)
}

fn build_prompt(
    req: &GenerateTestRequest,
    total: i32,
    scenario_count: i32,
    definition_count: i32,
) -> String {
    let excerpt: String = req.source_text.chars().take(12000).collect();
    format!(
        "You are a senior certification exam author ({style} style, similar to AWS/Pearson VUE).\n\
Generate EXACTLY {total} multiple-choice questions strictly grounded in the source material below.\n\
Requirements:\n\
- EXACTLY {scenario_count} questions (70%) must have q_type=\"scenario\" (realistic multi-sentence workplace/architecture scenario ending with a decision question).\n\
- EXACTLY {definition_count} questions (30%) must have q_type=\"definition\" (definitions, abbreviations, acronyms, core concepts).\n\
- Complexity preference: \"{complexity}\" (allowed values: \"low\", \"medium\", \"high\"). If \"mixed\", distribute across low/medium/high.\n\
- Every question MUST have exactly 4 plausible, distinct options and correct_index in 0..3.\n\
- Provide a concise, authoritative explanation for why the correct answer is right.\n\
Respond ONLY with a valid JSON array of objects with keys:\n\
q_type, complexity, topic, prompt, options (array of 4 strings), correct_index (0-3), explanation, source_excerpt.\n\n\
SOURCE MATERIAL:\n{excerpt}",
        style = req.exam_style,
        total = total,
        scenario_count = scenario_count,
        definition_count = definition_count,
        complexity = req.complexity,
        excerpt = excerpt
    )
}

async fn generate_via_openai(
    req: &GenerateTestRequest,
    settings: &AppSettings,
    total: i32,
    scenario_count: i32,
    definition_count: i32,
) -> Result<Vec<Question>, String> {
    let base = settings.api_base_url.trim_end_matches('/');
    let url = format!("{}/chat/completions", base);
    let client = reqwest::Client::builder()
        .timeout(Duration::from_secs(90))
        .build()
        .map_err(|e| e.to_string())?;

    let body = json!({
        "model": if settings.model_name.trim().is_empty() { "gpt-4o-mini" } else { settings.model_name.trim() },
        "temperature": 0.4,
        "messages": [
            { "role": "system", "content": "You output only strict JSON arrays of exam questions. No markdown fences." },
            { "role": "user", "content": build_prompt(req, total, scenario_count, definition_count) }
        ]
    });

    let resp = client
        .post(&url)
        .bearer_auth(settings.api_key.trim())
        .json(&body)
        .send()
        .await
        .map_err(|e| format!("OpenAI request failed: {}", e))?;

    if !resp.status().is_success() {
        return Err(format!("OpenAI HTTP {}", resp.status()));
    }
    let data: Value = resp.json().await.map_err(|e| e.to_string())?;
    let text = data["choices"][0]["message"]["content"]
        .as_str()
        .unwrap_or("[]");
    parse_ai_json_questions(text)
}

async fn generate_via_gemini(
    req: &GenerateTestRequest,
    settings: &AppSettings,
    total: i32,
    scenario_count: i32,
    definition_count: i32,
) -> Result<Vec<Question>, String> {
    let model = if settings.model_name.trim().is_empty() {
        "gemini-2.0-flash"
    } else {
        settings.model_name.trim()
    };
    let url = format!(
        "https://generativelanguage.googleapis.com/v1beta/models/{}:generateContent?key={}",
        model,
        settings.api_key.trim()
    );
    let client = reqwest::Client::builder()
        .timeout(Duration::from_secs(90))
        .build()
        .map_err(|e| e.to_string())?;

    let body = json!({
        "contents": [{ "parts": [{ "text": build_prompt(req, total, scenario_count, definition_count) }] }],
        "generationConfig": { "temperature": 0.4 }
    });

    let resp = client
        .post(&url)
        .json(&body)
        .send()
        .await
        .map_err(|e| format!("Gemini request failed: {}", e))?;

    if !resp.status().is_success() {
        return Err(format!("Gemini HTTP {}", resp.status()));
    }
    let data: Value = resp.json().await.map_err(|e| e.to_string())?;
    let text = data["candidates"][0]["content"]["parts"][0]["text"]
        .as_str()
        .unwrap_or("[]");
    parse_ai_json_questions(text)
}

fn parse_ai_json_questions(raw: &str) -> Result<Vec<Question>, String> {
    let trimmed = raw
        .trim()
        .trim_start_matches("```json")
        .trim_start_matches("```")
        .trim_end_matches("```")
        .trim();

    let start = trimmed.find('[').ok_or("No JSON array found in AI response")?;
    let end = trimmed.rfind(']').ok_or("Incomplete JSON array in AI response")?;
    let arr: Vec<Value> = serde_json::from_str(&trimmed[start..=end])
        .map_err(|e| format!("JSON parse error: {}", e))?;

    let mut out = Vec::new();
    for item in arr {
        let prompt = item["prompt"].as_str().unwrap_or("").trim().to_string();
        let options: Vec<String> = item["options"]
            .as_array()
            .map(|a| {
                a.iter()
                    .filter_map(|v| v.as_str().map(|s| s.trim().to_string()))
                    .collect()
            })
            .unwrap_or_default();
        if prompt.is_empty() || options.len() != 4 {
            continue;
        }
        let q_type = match item["q_type"].as_str().unwrap_or("scenario") {
            "definition" => "definition",
            _ => "scenario",
        };
        let complexity = match item["complexity"].as_str().unwrap_or("medium") {
            "low" | "medium" | "high" => item["complexity"].as_str().unwrap(),
            _ => "medium",
        };
        out.push(Question {
            id: String::new(),
            test_id: String::new(),
            rank_order: 0,
            q_type: q_type.to_string(),
            complexity: complexity.to_string(),
            topic: item["topic"].as_str().unwrap_or("Core Concepts").to_string(),
            prompt,
            options,
            correct_index: item["correct_index"].as_i64().unwrap_or(0).clamp(0, 3) as i32,
            explanation: item["explanation"].as_str().unwrap_or("").to_string(),
            quality_score: 0.0,
            validation_status: "valid".to_string(),
            validation_notes: Vec::new(),
            source_excerpt: item["source_excerpt"].as_str().unwrap_or("").to_string(),
        });
    }
    Ok(out)
}

// ---- Local Deterministic Offline Exam Synthesizer ----

fn generate_local_exam(
    req: &GenerateTestRequest,
    scenario_target: i32,
    definition_target: i32,
    seed_offset: usize,
) -> Vec<Question> {
    let sentences = extract_informative_sentences(&req.source_text);
    let terms = extract_key_terms(&req.source_text);
    let acronyms = extract_acronyms(&req.source_text);

    let fallback_topics = [
        "Architecture Design",
        "Security & Access Control",
        "High Availability",
        "Cost Optimization",
        "Operations & Monitoring",
        "Networking & Connectivity",
        "Data Protection",
        "Performance Efficiency",
        "Compliance & Governance",
        "Disaster Recovery",
    ];

    let scenario_frames_low = [
        ("A junior engineer is configuring a new environment described in your documentation.", "Which configuration directly follows the documented requirement?"),
        ("A small team is reviewing operational procedures for their workload.", "Which action best matches the guideline stated in the source material?"),
        ("During onboarding, a developer needs to verify how a core component works.", "Which statement accurately reflects the documented behavior?"),
        ("An analyst is auditing a basic workflow against team standards.", "Which option aligns with the baseline expectation described in the guide?"),
        ("A project coordinator is drafting a checklist for an upcoming release.", "Which practice should be included based on the reference material?"),
    ];
    let scenario_frames_med = [
        ("A growing enterprise is modernizing its production workload while maintaining strict reliability targets.", "Which architectural decision BEST satisfies this requirement based on the source guidance?"),
        ("An operations team recently observed inconsistent behavior during peak traffic windows and wants a standardized fix.", "Which approach should the team implement FIRST?"),
        ("A solutions architect is preparing a design review for a regulated business unit with audit obligations.", "Which option aligns MOST closely with the documented best practice?"),
        ("A cloud platform team must balance deployment speed, security posture, and maintainability across multiple environments.", "Which solution is MOST appropriate?"),
        ("Multiple product squads are sharing foundational assets and need consistent accountability across lifecycles.", "Which action BEST resolves this operational gap?"),
        ("Before scaling a new analytical capability into production, reviewers flag governance and quality risks.", "Which control directly mitigates these risks according to the guide?"),
    ];
    let scenario_frames_high = [
        ("A global organization faces strict SLA commitments, multi-region failover requirements, and zero-trust security audits across distributed teams.", "Which combination of design choices delivers the MOST resilient, compliant outcome with minimal operational overhead?"),
        ("Following a post-incident review, leadership mandates eliminating single points of failure while simultaneously reducing manual intervention and long-term cost.", "Which strategy BEST addresses all of these constraints?"),
        ("A principal architect is redesigning a mission-critical pipeline under tight latency, data integrity, and least-privilege constraints.", "Which implementation fulfills EVERY stated constraint according to the source specification?"),
        ("An enterprise governance board is consolidating disparate regional platforms ahead of a strict regulatory inspection with zero tolerance for drift.", "Which remediation plan BEST establishes auditable, end-to-end compliance?"),
        ("A heavily regulated business unit must synchronize lineage, versioning, and automated quality gates across dozens of cross-functional pipelines.", "Which operating approach yields the MOST sustainable long-term maturity?"),
        ("During peak load, conflicting schema changes across upstream producers threaten downstream SLA guarantees and reproducibility.", "Which corrective design BEST prevents recurrence without stalling delivery velocity?"),
    ];

    let distractor_templates = [
        "Bypass automated governance controls and rely solely on ad-hoc manual reviews by on-call engineers",
        "Consolidate all workloads into a single unmonitored instance to minimize initial configuration steps",
        "Disable encryption and audit logging temporarily to avoid evaluating security policies",
        "Replicate raw configuration files manually across environments without validation checks",
        "Schedule weekly full-system restarts instead of addressing the documented root requirement",
        "Defer compliance verification until after a production outage triggers an executive review",
        "Grant unrestricted global administrative permissions to every service component by default",
        "Remove backup retention policies to reduce short-term storage footprint unconditionally",
        "Expose internal management interfaces directly to untrusted public networks without filtering",
        "Hardcode static long-term credentials inside shared source repositories for convenience",
    ];

    let mut out = Vec::new();
    let pick_complexity = |idx: usize| -> &'static str {
        match req.complexity.as_str() {
            "low" => "low",
            "medium" => "medium",
            "high" => "high",
            _ => match idx % 3 {
                0 => "low",
                1 => "medium",
                _ => "high",
            },
        }
    };

    // 1. Generate 70% Scenario-Based Questions
    for raw_i in 0..scenario_target as usize {
        let i = raw_i + seed_offset;
        let complexity = pick_complexity(i);
        let sentence = if !sentences.is_empty() {
            &sentences[i % sentences.len()]
        } else {
            "Systems must enforce least-privilege access, maintain high availability, and monitor operational metrics continuously."
        };
        let topic = terms
            .get(i % terms.len().max(1))
            .map(|s| capitalize_words(s))
            .unwrap_or_else(|| fallback_topics[i % fallback_topics.len()].to_string());

        let (context, ask) = match complexity {
            "low" => scenario_frames_low[i % scenario_frames_low.len()],
            "high" => scenario_frames_high[i % scenario_frames_high.len()],
            _ => scenario_frames_med[i % scenario_frames_med.len()],
        };

        let key_fact = shorten_clause(sentence, 150);
        let prompt = format!(
            "{} Regarding {}, the target specification states that {}. {}",
            context,
            topic,
            lowercase_first(&strip_trailing_period(&key_fact)),
            ask
        );

        let correct_text = format!(
            "Implement {} controls aligned with: {}",
            topic,
            shorten_clause(sentence, 115)
        );
        let d1 = distractor_templates[(i * 3) % distractor_templates.len()].to_string();
        let d2 = distractor_templates[(i * 3 + 1) % distractor_templates.len()].to_string();
        let d3 = distractor_templates[(i * 3 + 2) % distractor_templates.len()].to_string();

        let (options, correct_index) = rotate_options(vec![correct_text, d1, d2, d3], i + 1);
        out.push(Question {
            id: String::new(),
            test_id: String::new(),
            rank_order: 0,
            q_type: "scenario".to_string(),
            complexity: complexity.to_string(),
            topic,
            prompt,
            options,
            correct_index,
            explanation: format!(
                "Grounded in source material ({}): \"{}\"",
                req.source_filename,
                shorten_clause(sentence, 180)
            ),
            quality_score: 0.0,
            validation_status: "valid".to_string(),
            validation_notes: Vec::new(),
            source_excerpt: shorten_clause(sentence, 180),
        });
    }

    // 2. Generate 30% Definition / Abbreviation Questions
    let known_acronyms: HashMap<&str, &str> = [
        ("AWS", "Amazon Web Services — a comprehensive cloud computing platform"),
        ("IAM", "Identity and Access Management — controlling authentication and least-privilege permissions"),
        ("VPC", "Virtual Private Cloud — an isolated virtual network environment in the cloud"),
        ("S3", "Simple Storage Service — scalable object storage for backups, lakes, and static assets"),
        ("EC2", "Elastic Compute Cloud — resizable virtual server capacity in the cloud"),
        ("RDS", "Relational Database Service — managed SQL database engine with automated patching and backups"),
        ("CDN", "Content Delivery Network — globally distributed edge servers that reduce latency"),
        ("RPO", "Recovery Point Objective — maximum acceptable data loss measured in time"),
        ("RTO", "Recovery Time Objective — maximum acceptable downtime after a disruption"),
        ("SLA", "Service Level Agreement — formal uptime or performance commitment between provider and customer"),
        ("API", "Application Programming Interface — structured contract enabling software components to communicate"),
        ("DNS", "Domain Name System — translates human-readable domain names into IP addresses"),
        ("CIDR", "Classless Inter-Domain Routing — IP addressing notation using network prefix lengths"),
        ("KMS", "Key Management Service — centralized creation and lifecycle control of cryptographic keys"),
        ("TLS", "Transport Layer Security — cryptographic protocol securing data in transit"),
        ("MFA", "Multi-Factor Authentication — verifying identity using two or more independent factors"),
        ("CI/CD", "Continuous Integration / Continuous Delivery — automated build, test, and deployment pipeline"),
        ("RBAC", "Role-Based Access Control — assigning permissions based on organizational roles"),
        ("SOC", "System and Organization Controls / Security Operations Center"),
        ("JSON", "JavaScript Object Notation — lightweight text format for structured data exchange"),
        ("SQL", "Structured Query Language — standard language for querying and managing relational databases"),
        ("NAT", "Network Address Translation — enables private subnet resources to make outbound requests safely"),
    ]
    .into_iter()
    .collect();

    for raw_i in 0..definition_target as usize {
        let i = raw_i + seed_offset;
        let complexity = pick_complexity(i + scenario_target as usize);

        if i < acronyms.len() {
            let abbr = &acronyms[i];
            let definition = known_acronyms
                .get(abbr.as_str())
                .map(|s| s.to_string())
                .unwrap_or_else(|| {
                    let context = sentences
                        .iter()
                        .find(|s| s.contains(abbr.as_str()))
                        .map(|s| shorten_clause(s, 110))
                        .unwrap_or_else(|| {
                            format!("A specialized concept or standard referenced in {}", req.source_filename)
                        });
                    format!("{} — referenced in the source as: {}", abbr, context)
                });
            let def_prompts = [
                format!("What does the abbreviation \"{}\" stand for or represent in {}?", abbr, req.exam_style),
                format!("Which description accurately explains the acronym \"{}\"?", abbr),
                format!("When reviewing technical documentation, how is \"{}\" defined?", abbr),
                format!("Select the BEST definition for the abbreviation \"{}\".", abbr),
            ];
            let prompt = def_prompts[i % def_prompts.len()].clone();
            let d1 = "A deprecated legacy protocol used solely for offline tape-backup scheduling".to_string();
            let d2 = "An internal billing code denoting discounted multi-year hardware reservations".to_string();
            let d3 = "A proprietary client-side rendering engine unrelated to architecture or governance".to_string();
            let (options, correct_index) = rotate_options(vec![definition, d1, d2, d3], i + 3);
            out.push(Question {
                id: String::new(),
                test_id: String::new(),
                rank_order: 0,
                q_type: "definition".to_string(),
                complexity: complexity.to_string(),
                topic: format!("Terminology: {}", abbr),
                prompt,
                options,
                correct_index,
                explanation: format!(
                    "\"{}\" is a key abbreviation appearing in {}. Understanding acronyms accurately is essential for {} exams.",
                    abbr, req.source_filename, req.exam_style
                ),
                quality_score: 0.0,
                validation_status: "valid".to_string(),
                validation_notes: Vec::new(),
                source_excerpt: format!("Term/Abbreviation: {}", abbr),
            });
        } else {
            let term = terms
                .get((i * 2) % terms.len().max(1))
                .map(|s| capitalize_words(s))
                .unwrap_or_else(|| format!("Key Concept {}", i + 1));
            let sentence = sentences
                .iter()
                .find(|s| s.to_lowercase().contains(&term.to_lowercase()))
                .or_else(|| sentences.get(i % sentences.len().max(1)))
                .map(|s| s.as_str())
                .unwrap_or("A foundational principle documented in the reference specification.");
            let prompt = format!(
                "Which statement BEST defines \"{}\" according to the uploaded source material?",
                term
            );
            let correct_text = shorten_clause(sentence, 130);
            let d1 = "An optional feature that permanently disables monitoring and access validation.".to_string();
            let d2 = "A manual workaround reserved strictly for emergency decommissioning events.".to_string();
            let d3 = "An unrelated legacy specification superseded by ad-hoc spreadsheet tracking.".to_string();
            let (options, correct_index) = rotate_options(vec![correct_text, d1, d2, d3], i + 2);
            out.push(Question {
                id: String::new(),
                test_id: String::new(),
                rank_order: 0,
                q_type: "definition".to_string(),
                complexity: complexity.to_string(),
                topic: term,
                prompt,
                options,
                correct_index,
                explanation: format!(
                    "Directly defined from source material: \"{}\"",
                    shorten_clause(sentence, 175)
                ),
                quality_score: 0.0,
                validation_status: "valid".to_string(),
                validation_notes: Vec::new(),
                source_excerpt: shorten_clause(sentence, 175),
            });
        }
    }

    out
}

fn rotate_options(mut opts: Vec<String>, shift: usize) -> (Vec<String>, i32) {
    let n = opts.len();
    let s = shift % n;
    opts.rotate_right(s);
    (opts, s as i32)
}

// ---- Validation & Ranking Pipeline ----

pub fn validate_and_rank(
    questions: &mut Vec<Question>,
    source_text: &str,
    engine_used: &str,
) -> ValidationSummary {
    let source_tokens = tokenize(source_text);
    let mut seen_items: Vec<(String, String, HashSet<String>)> = Vec::new();
    let mut duplicate_pairs = 0;

    for q in questions.iter_mut() {
        let mut score: f64 = 100.0;
        let mut notes: Vec<String> = Vec::new();
        let mut flagged = false;
        let mut warned = false;

        // 1. Structural checks
        if q.prompt.trim().len() < 35 {
            score -= 22.0;
            warned = true;
            notes.push("Prompt is unusually short".to_string());
        }
        if q.options.len() != 4 {
            score -= 40.0;
            flagged = true;
            notes.push("Expected exactly 4 options".to_string());
        } else {
            let unique_opts: HashSet<String> =
                q.options.iter().map(|o| o.trim().to_lowercase()).collect();
            if unique_opts.len() < 4 {
                score -= 30.0;
                flagged = true;
                notes.push("Duplicate answer options detected".to_string());
            }
            if q.options.iter().any(|o| o.trim().is_empty()) {
                score -= 35.0;
                flagged = true;
                notes.push("Blank option detected".to_string());
            }
        }
        if q.explanation.trim().len() < 20 {
            score -= 10.0;
            warned = true;
            notes.push("Brief or missing rationale".to_string());
        }

        // 2. Option length balance (anti-giveaway heuristic)
        if q.options.len() == 4 {
            let lens: Vec<usize> = q.options.iter().map(|o| o.len()).collect();
            let avg = lens.iter().sum::<usize>() as f64 / 4.0;
            let correct_len = lens[q.correct_index.clamp(0, 3) as usize] as f64;
            if avg > 0.0 && correct_len > avg * 1.9 {
                score -= 5.0;
                notes.push("Correct option noticeably longer than distractors".to_string());
            }
        }

        // 3. Groundedness against source text
        let q_tokens = tokenize(&format!("{} {}", q.prompt, q.explanation));
        if !q_tokens.is_empty() && !source_tokens.is_empty() {
            let overlap = q_tokens.intersection(&source_tokens).count() as f64;
            let ratio = overlap / q_tokens.len() as f64;
            if ratio < 0.15 {
                score -= 14.0;
                warned = true;
                notes.push("Low term overlap with source document".to_string());
            } else if ratio >= 0.35 {
                notes.push("Strong source grounding".to_string());
            }
        }

        // 4. Scenario quality bonus/check
        if q.q_type == "scenario" && q.prompt.len() >= 110 {
            notes.push("Rich scenario framing".to_string());
        } else if q.q_type == "scenario" && q.prompt.len() < 75 {
            score -= 8.0;
            warned = true;
            notes.push("Scenario framing could be more realistic".to_string());
        }

        // 5. Duplicate detection via Jaccard similarity
        // Compare topic + prompt + explanation so distinct acronyms/definitions sharing boilerplate
        // phrasing are not falsely flagged as duplicates.
        let compare_tokens = tokenize(&format!("{} {} {}", q.topic, q.prompt, q.explanation));
        let norm_topic = q.topic.trim().to_lowercase();
        let mut max_sim = 0.0_f64;
        for (prev_type, prev_topic, prev_tokens) in &seen_items {
            if q.q_type == "definition" && prev_type == "definition" && norm_topic != *prev_topic {
                continue;
            }
            let inter = compare_tokens.intersection(prev_tokens).count() as f64;
            let union = compare_tokens.union(prev_tokens).count() as f64;
            if union > 0.0 {
                let sim = inter / union;
                if sim > max_sim {
                    max_sim = sim;
                }
            }
        }
        if max_sim >= 0.78 {
            duplicate_pairs += 1;
            score -= 25.0;
            flagged = true;
            notes.push(format!("High similarity ({:.0}%) with another question", max_sim * 100.0));
        } else if max_sim >= 0.62 {
            score -= 8.0;
            warned = true;
            notes.push(format!("Moderate overlap ({:.0}%) with another item", max_sim * 100.0));
        }
        seen_items.push((q.q_type.clone(), norm_topic, compare_tokens));

        // Mild complexity depth weighting for natural ranking spread
        score += match q.complexity.as_str() {
            "high" => 2.0,
            "medium" => 1.0,
            _ => 0.0,
        };

        let final_score = score.clamp(10.0, 99.0);
        q.quality_score = (final_score * 10.0).round() / 10.0;
        q.validation_status = if flagged {
            "flagged".to_string()
        } else if warned {
            "warning".to_string()
        } else {
            "valid".to_string()
        };
        if notes.is_empty() {
            notes.push("Schema & quality checks passed".to_string());
        }
        q.validation_notes = notes;
    }

    // Rank highest quality first
    questions.sort_by(|a, b| {
        b.quality_score
            .partial_cmp(&a.quality_score)
            .unwrap_or(std::cmp::Ordering::Equal)
    });
    for (idx, q) in questions.iter_mut().enumerate() {
        q.rank_order = (idx + 1) as i32;
    }

    let total = questions.len() as i32;
    let valid_count = questions.iter().filter(|q| q.validation_status == "valid").count() as i32;
    let warning_count = questions.iter().filter(|q| q.validation_status == "warning").count() as i32;
    let flagged_count = questions.iter().filter(|q| q.validation_status == "flagged").count() as i32;
    let scenario_count = questions.iter().filter(|q| q.q_type == "scenario").count() as i32;
    let definition_count = questions.iter().filter(|q| q.q_type == "definition").count() as i32;
    let scenario_percent = if total > 0 {
        (scenario_count as f64 / total as f64) * 100.0
    } else {
        0.0
    };
    let avg_quality_score = if total > 0 {
        questions.iter().map(|q| q.quality_score).sum::<f64>() / total as f64
    } else {
        0.0
    };
    let min_quality_score = questions
        .iter()
        .map(|q| q.quality_score)
        .fold(f64::INFINITY, f64::min);
    let max_quality_score = questions
        .iter()
        .map(|q| q.quality_score)
        .fold(0.0_f64, f64::max);

    ValidationSummary {
        total_questions: total,
        valid_count,
        warning_count,
        flagged_count,
        scenario_count,
        definition_count,
        scenario_percent,
        avg_quality_score,
        min_quality_score: if min_quality_score.is_finite() { min_quality_score } else { 0.0 },
        max_quality_score,
        duplicate_pairs,
        engine_used: engine_used.to_string(),
        fallback_reason: None,
    }
}

// ---- Text Helpers ----

fn extract_informative_sentences(text: &str) -> Vec<String> {
    let skip_prefixes = [
        "learning objective:",
        "table of contents",
        "by the end of this reading",
        "objectives:",
    ];
    let mut out = Vec::new();
    for raw in text.split(&['.', '\n', '!', '?'][..]) {
        let s = raw.split_whitespace().collect::<Vec<_>>().join(" ");
        let lower = s.to_lowercase();
        if skip_prefixes.iter().any(|p| lower.starts_with(p)) {
            continue;
        }
        if s.len() >= 40 && s.len() <= 360 {
            out.push(s);
        }
    }
    if out.is_empty() {
        let trimmed = text.split_whitespace().collect::<Vec<_>>().join(" ");
        if !trimmed.is_empty() {
            out.push(shorten_clause(&trimmed, 220));
        }
    }
    out
}

fn extract_key_terms(text: &str) -> Vec<String> {
    let mut counts: HashMap<String, usize> = HashMap::new();
    for token in text.split(|c: char| !c.is_alphanumeric() && c != '-') {
        let clean = token.trim_matches('-').to_lowercase();
        if clean.len() < 4 || clean.chars().all(|c| c.is_numeric()) {
            continue;
        }
        if STOP_WORDS.contains(&clean.as_str()) {
            continue;
        }
        *counts.entry(clean).or_insert(0) += 1;
    }
    let mut pairs: Vec<(String, usize)> = counts.into_iter().collect();
    pairs.sort_by(|a, b| b.1.cmp(&a.1));
    pairs.into_iter().take(40).map(|(k, _)| k).collect()
}

fn extract_acronyms(text: &str) -> Vec<String> {
    let mut seen = HashSet::new();
    let mut out = Vec::new();
    for token in text.split(|c: char| !c.is_alphanumeric() && c != '/') {
        let t = token.trim_matches('/');
        if t.len() >= 2
            && t.len() <= 6
            && t.chars().any(|c| c.is_ascii_uppercase())
            && t.chars().all(|c| c.is_ascii_uppercase() || c.is_ascii_digit() || c == '/')
        {
            if !seen.contains(t) && t != "THE" && t != "AND" && t != "FOR" && t != "NOT" {
                seen.insert(t.to_string());
                out.push(t.to_string());
            }
        }
    }
    out
}

fn tokenize(text: &str) -> HashSet<String> {
    text.split(|c: char| !c.is_alphanumeric())
        .map(|s| s.to_lowercase())
        .filter(|s| s.len() >= 3 && !STOP_WORDS.contains(&s.as_str()))
        .collect()
}

fn shorten_clause(s: &str, max_len: usize) -> String {
    let trimmed = s.trim();
    if trimmed.chars().count() <= max_len {
        return trimmed.to_string();
    }
    let mut buf = String::new();
    for word in trimmed.split_whitespace() {
        if buf.len() + word.len() + 1 > max_len {
            break;
        }
        if !buf.is_empty() {
            buf.push(' ');
        }
        buf.push_str(word);
    }
    format!("{}...", buf)
}

fn strip_trailing_period(s: &str) -> String {
    s.trim().trim_end_matches('.').to_string()
}

fn lowercase_first(s: &str) -> String {
    let mut c = s.chars();
    match c.next() {
        None => String::new(),
        Some(f) => f.to_lowercase().collect::<String>() + c.as_str(),
    }
}

fn capitalize_words(s: &str) -> String {
    s.split_whitespace()
        .map(|w| {
            let mut c = w.chars();
            match c.next() {
                None => String::new(),
                Some(f) => f.to_uppercase().collect::<String>() + c.as_str(),
            }
        })
        .collect::<Vec<_>>()
        .join(" ")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn chunked_batches_preserve_exact_totals() {
        for (total, sc, def) in [(10, 7, 3), (30, 21, 9), (50, 35, 15)] {
            let batches = build_generation_batches(total, sc, def, 15);
            assert!(batches.iter().all(|(s, d)| s + d <= 15));
            assert_eq!(batches.iter().map(|(s, _)| s).sum::<i32>(), sc);
            assert_eq!(batches.iter().map(|(_, d)| d).sum::<i32>(), def);
        }
    }

    #[tokio::test]
    async fn test_connection_local_succeeds() {
        let s = AppSettings {
            ai_provider: "local".to_string(),
            api_base_url: String::new(),
            api_key: String::new(),
            model_name: String::new(),
            default_passing_score: 70.0,
            db_path: String::new(),
        };
        let res = test_connection(&s).await;
        assert!(res.ok);
    }

    #[tokio::test]
    async fn empty_openai_key_reports_explicit_fallback_reason() {
        let req = GenerateTestRequest {
            title: "Fallback Test".to_string(),
            description: String::new(),
            source_filename: "notes.txt".to_string(),
            source_type: "txt".to_string(),
            source_text: "IAM roles enforce least privilege and VPC uses CIDR blocks with NAT Gateway for outbound patching. RPO and RTO define recovery targets.".to_string(),
            exam_style: "AWS Certification".to_string(),
            question_count: 10,
            complexity: "medium".to_string(),
            time_limit_minutes: 20,
            passing_score: 70.0,
            created_by: "usr-admin-001".to_string(),
        };
        let s = AppSettings {
            ai_provider: "openai".to_string(),
            api_base_url: "https://api.openai.com/v1".to_string(),
            api_key: "".to_string(),
            model_name: "gpt-4o-mini".to_string(),
            default_passing_score: 70.0,
            db_path: String::new(),
        };
        let (qs, validation) = generate_and_rank_questions(&req, &s).await.unwrap();
        assert_eq!(qs.len(), 10);
        assert_eq!(validation.scenario_count, 7);
        assert_eq!(validation.definition_count, 3);
        assert!(validation.fallback_reason.is_some());
    }
}
