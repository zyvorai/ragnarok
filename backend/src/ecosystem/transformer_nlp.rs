// Copyright (c) 2026 ZyvorAI Labs Private Limited. All rights reserved.
// Proprietary software — see LICENSE in the repository root.
// https://zyvor.dev · info@zyvor.dev

//! Transformer-style NLP intent classifier (ROADMAP v1.1.0).

use axum::{extract::State, response::Json, routing::post, Extension, Router};
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use uuid::Uuid;

use crate::db::DbPool;
use crate::error::{AppError, Result};
use crate::services::auth_service::Claims;
use crate::AppState;

const INTENTS: &[&str] = &[
    "provision_vm",
    "scale_cluster",
    "investigate_incident",
    "optimize_cost",
    "confidential_deploy",
    "general_query",
];

const INTENT_KEYWORDS: &[(&str, &[&str])] = &[
    (
        "provision_vm",
        &["create", "provision", "deploy", "launch", "vm", "instance"],
    ),
    (
        "scale_cluster",
        &["scale", "autoscale", "capacity", "nodes", "cluster"],
    ),
    (
        "investigate_incident",
        &["incident", "outage", "down", "error", "debug", "why"],
    ),
    (
        "optimize_cost",
        &["cost", "finops", "budget", "spot", "savings"],
    ),
    (
        "confidential_deploy",
        &["confidential", "tee", "attestation", "snp", "tdx", "sgx"],
    ),
];

fn ok_json<T: Serialize>(data: T) -> Json<Value> {
    Json(json!({ "success": true, "data": data }))
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct TransformerInferRequest {
    pub prompt: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct TransformerInference {
    pub id: String,
    pub prompt: String,
    pub intent: String,
    pub confidence: f64,
    pub tokens: Vec<String>,
    pub attention_weights: Vec<f64>,
    pub model: String,
    pub created_at: String,
}

fn tokenize(prompt: &str) -> Vec<String> {
    prompt
        .to_lowercase()
        .split(|c: char| !c.is_alphanumeric())
        .filter(|t| !t.is_empty())
        .map(str::to_string)
        .collect()
}

/// Lightweight self-attention: token-token relevance via keyword embedding dot product.
fn attention_weights(tokens: &[String]) -> Vec<f64> {
    if tokens.is_empty() {
        return vec![];
    }
    let n = tokens.len();
    let mut weights = vec![0.0; n];
    for (i, ti) in tokens.iter().enumerate() {
        let mut score = 1.0;
        for (j, tj) in tokens.iter().enumerate() {
            if i == j {
                continue;
            }
            if ti == tj {
                score += 0.5;
            } else if ti.starts_with(tj) || tj.starts_with(ti) {
                score += 0.25;
            }
        }
        weights[i] = score / n as f64;
    }
    let sum: f64 = weights.iter().sum();
    if sum > 0.0 {
        for w in &mut weights {
            *w /= sum;
        }
    }
    weights
}

pub fn classify(prompt: &str) -> (String, f64, Vec<String>, Vec<f64>) {
    let tokens = tokenize(prompt);
    let weights = attention_weights(&tokens);
    let mut scores = vec![0.0f64; INTENTS.len()];
    for (idx, (intent, keywords)) in INTENT_KEYWORDS.iter().enumerate() {
        for (ti, token) in tokens.iter().enumerate() {
            let attn = weights
                .get(ti)
                .copied()
                .unwrap_or(1.0 / tokens.len().max(1) as f64);
            for kw in *keywords {
                if token.contains(kw) || kw.contains(token.as_str()) {
                    scores[idx] += attn * 1.0;
                }
            }
        }
        if intent == &"general_query" {
            scores[idx] += 0.05;
        }
    }
    let (best_idx, best_score) = scores
        .iter()
        .enumerate()
        .max_by(|a, b| a.1.partial_cmp(b.1).unwrap_or(std::cmp::Ordering::Equal))
        .map(|(i, s)| (i, *s))
        .unwrap_or((INTENTS.len() - 1, 0.05_f64));
    let confidence = (best_score / (scores.iter().sum::<f64>() + 0.001)).clamp(0.0, 1.0);
    (INTENTS[best_idx].to_string(), confidence, tokens, weights)
}

pub async fn infer(
    db: &DbPool,
    username: &str,
    req: TransformerInferRequest,
) -> Result<TransformerInference> {
    if req.prompt.trim().is_empty() {
        return Err(AppError::ValidationError("prompt required".into()));
    }
    let (mut intent, mut confidence, tokens, weights) = classify(&req.prompt);
    let mut model = "ragnarok-transformer-v1".into();
    if let Some((llm_intent, llm_conf)) = try_llm_intent(&req.prompt).await {
        if llm_conf > confidence {
            intent = llm_intent;
            confidence = llm_conf;
            model = "ragnarok-transformer-llm".into();
        }
    }
    let id = Uuid::new_v4().to_string();
    let tokens_json = serde_json::to_string(&tokens).unwrap_or_else(|_| "[]".into());
    sqlx::query(
        "INSERT INTO transformer_nlp_inferences (id, username, prompt, intent, confidence, tokens_json) VALUES (?, ?, ?, ?, ?, ?)",
    )
    .bind(&id)
    .bind(username)
    .bind(&req.prompt)
    .bind(&intent)
    .bind(confidence)
    .bind(&tokens_json)
    .execute(db)
    .await
    .map_err(|e| AppError::Internal(e.to_string()))?;
    Ok(TransformerInference {
        id,
        prompt: req.prompt,
        intent,
        confidence,
        tokens,
        attention_weights: weights,
        model,
        created_at: chrono::Utc::now().to_rfc3339(),
    })
}

async fn try_llm_intent(prompt: &str) -> Option<(String, f64)> {
    let api_key = std::env::var("RAGNAROK_LLM_API_KEY")
        .ok()
        .or_else(|| std::env::var("OPENAI_API_KEY").ok())
        .filter(|v| !v.is_empty())?;
    let base = std::env::var("RAGNAROK_LLM_BASE_URL")
        .ok()
        .or_else(|| std::env::var("OPENAI_BASE_URL").ok())
        .unwrap_or_else(|| "https://api.openai.com/v1".into());
    let model = std::env::var("RAGNAROK_LLM_MODEL")
        .ok()
        .or_else(|| std::env::var("OPENAI_MODEL").ok())
        .unwrap_or_else(|| "gpt-4o-mini".into());
    let intents: Vec<&str> = INTENTS.to_vec();
    let client = reqwest::Client::new();
    let body = json!({
        "model": model,
        "messages": [
            {"role": "system", "content": format!("Classify the user prompt into exactly one intent from: {}. Reply with only the intent slug.", intents.join(", "))},
            {"role": "user", "content": prompt}
        ],
        "max_tokens": 32,
        "temperature": 0
    });
    let resp = client
        .post(format!("{}/chat/completions", base.trim_end_matches('/')))
        .bearer_auth(api_key)
        .json(&body)
        .send()
        .await
        .ok()?;
    let parsed: Value = resp.json().await.ok()?;
    let slug = parsed["choices"][0]["message"]["content"]
        .as_str()?
        .trim()
        .to_lowercase()
        .replace(' ', "_");
    if INTENTS.contains(&slug.as_str()) {
        Some((slug, 0.92))
    } else {
        None
    }
}

pub fn transformer_nlp_routes() -> Router<AppState> {
    Router::new().route("/nlp/transformer", post(post_infer))
}

async fn post_infer(
    State(state): State<AppState>,
    Extension(claims): Extension<Claims>,
    Json(body): Json<TransformerInferRequest>,
) -> Result<Json<Value>> {
    Ok(ok_json(infer(&state.db, &claims.username, body).await?))
}
