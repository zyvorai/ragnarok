// Copyright (c) 2026 ZyvorAI Labs Private Limited. All rights reserved.
// Proprietary software — see LICENSE in the repository root.
// https://zyvor.dev · info@zyvor.dev

//! GraphQL AST parser and executor for API unification (phases 701–710).

use graphql_parser::query::{Definition, OperationDefinition, Selection, SelectionSet};
use serde_json::{json, Value};

use crate::db::DbPool;
use crate::ecosystem::phases::catalog;
use crate::error::{AppError, Result};

type GqlText = String;

pub struct GraphQlContext<'a> {
    pub db: &'a DbPool,
    pub username: &'a str,
}

pub async fn parse_and_execute(query: &str, variables: &Value) -> Result<Value> {
    parse_and_execute_with_context(query, variables, None).await
}

pub async fn parse_and_execute_with_context(
    query: &str,
    variables: &Value,
    ctx: Option<GraphQlContext<'_>>,
) -> Result<Value> {
    let doc = graphql_parser::parse_query::<GqlText>(query)
        .map_err(|e| AppError::ValidationError(format!("graphql parse error: {e}")))?;

    let mut results = serde_json::Map::new();
    for def in &doc.definitions {
        if let Definition::Operation(op) = def {
            match op {
                OperationDefinition::SelectionSet(s) => {
                    execute_selection_set(s, variables, &mut results, ctx.as_ref()).await?;
                }
                OperationDefinition::Query(q) => {
                    execute_selection_set(&q.selection_set, variables, &mut results, ctx.as_ref())
                        .await?;
                }
                OperationDefinition::Mutation(m) => {
                    execute_selection_set(&m.selection_set, variables, &mut results, ctx.as_ref())
                        .await?;
                }
                OperationDefinition::Subscription(s) => {
                    execute_selection_set(&s.selection_set, variables, &mut results, ctx.as_ref())
                        .await?;
                }
            }
        }
    }
    Ok(Value::Object(results))
}

async fn execute_selection_set(
    sel: &SelectionSet<'_, GqlText>,
    variables: &Value,
    out: &mut serde_json::Map<String, Value>,
    ctx: Option<&GraphQlContext<'_>>,
) -> Result<()> {
    for item in &sel.items {
        if let Selection::Field(field) = item {
            let key = field
                .alias
                .as_ref()
                .cloned()
                .unwrap_or_else(|| field.name.clone());
            let value = resolve_field(&field.name, &field.selection_set, variables, ctx).await?;
            out.insert(key, value);
        }
    }
    Ok(())
}

async fn resolve_field(
    name: &str,
    nested: &SelectionSet<'_, GqlText>,
    variables: &Value,
    ctx: Option<&GraphQlContext<'_>>,
) -> Result<Value> {
    match name {
        "health" => {
            let mut obj = serde_json::Map::new();
            if nested.items.is_empty() {
                obj.insert("status".into(), json!("ok"));
                obj.insert(
                    "version".into(),
                    json!(std::env::var("RAGNAROK_VERSION").unwrap_or_else(|_| env!("CARGO_PKG_VERSION").into())),
                );
            } else {
                for item in &nested.items {
                    if let Selection::Field(f) = item {
                        match f.name.as_str() {
                            "status" => {
                                obj.insert("status".into(), json!("ok"));
                            }
                            "version" => {
                                obj.insert(
                                    "version".into(),
                                    json!(std::env::var("RAGNAROK_VERSION")
                                        .unwrap_or_else(|_| env!("CARGO_PKG_VERSION").into())),
                                );
                            }
                            other => {
                                return Err(AppError::ValidationError(format!(
                                    "unknown health field: {other}"
                                )));
                            }
                        }
                    }
                }
            }
            Ok(Value::Object(obj))
        }
        "phaseCatalog" => {
            let cat = catalog();
            let from = arg_u32(variables, "fromPhase").unwrap_or(cat.from_phase);
            let to = arg_u32(variables, "toPhase").unwrap_or(cat.to_phase);
            let phases: Vec<Value> = cat
                .phases
                .iter()
                .filter(|p| p.id >= from && p.id <= to)
                .take(100)
                .map(|p| {
                    json!({
                        "id": p.id,
                        "name": p.name,
                        "theme": p.theme,
                        "status": format!("{:?}", p.status).to_lowercase(),
                    })
                })
                .collect();
            Ok(json!({
                "fromPhase": from,
                "toPhase": to,
                "shipped": cat.shipped,
                "phases": phases,
            }))
        }
        "ecosystemSummary" => {
            let cat = catalog();
            Ok(json!({
                "fromPhase": cat.from_phase,
                "toPhase": cat.to_phase,
                "shipped": cat.shipped,
                "total": cat.phases.len(),
            }))
        }
        "activatePhase" => {
            let Some(ctx) = ctx else {
                return Err(AppError::ValidationError(
                    "activatePhase requires authenticated GraphQL context".into(),
                ));
            };
            let phase_id = arg_u32(variables, "phaseId")
                .ok_or_else(|| AppError::ValidationError("phaseId required".into()))?;
            let note = variables
                .get("note")
                .and_then(|v| v.as_str())
                .map(str::to_string);
            let row = if (841..=890).contains(&phase_id) {
                let a = crate::ecosystem::phase841_890::activate_phase(
                    ctx.db, phase_id, ctx.username, note,
                )
                .await?;
                json!({
                    "id": a.id,
                    "phaseId": a.phase_id,
                    "username": a.username,
                    "note": a.note,
                    "activatedAt": a.activated_at,
                })
            } else if (791..=840).contains(&phase_id) {
                let a = crate::ecosystem::phase791_840::activate_phase(
                    ctx.db, phase_id, ctx.username, note,
                )
                .await?;
                json!({
                    "id": a.id,
                    "phaseId": a.phase_id,
                    "username": a.username,
                    "note": a.note,
                    "activatedAt": a.activated_at,
                })
            } else if (741..=790).contains(&phase_id) {
                let a = crate::ecosystem::phase741_790::activate_phase(
                    ctx.db, phase_id, ctx.username, note,
                )
                .await?;
                json!({
                    "id": a.id,
                    "phaseId": a.phase_id,
                    "username": a.username,
                    "note": a.note,
                    "activatedAt": a.activated_at,
                })
            } else if (391..=690).contains(&phase_id) {
                let a = crate::ecosystem::phase391_690::activate_phase(
                    ctx.db, phase_id, ctx.username, note,
                )
                .await?;
                json!({
                    "id": a.id,
                    "phaseId": a.phase_id,
                    "username": a.username,
                    "note": a.note,
                    "activatedAt": a.activated_at,
                })
            } else {
                return Err(AppError::ValidationError(format!(
                    "phase {phase_id} is outside activatable catalog ranges"
                )));
            };
            Ok(row)
        }
        other => Err(AppError::ValidationError(format!(
            "unknown field: {other} — supported queries: health, phaseCatalog, ecosystemSummary; mutations: activatePhase"
        ))),
    }
}

fn arg_u32(variables: &Value, key: &str) -> Option<u32> {
    variables
        .get(key)
        .and_then(|v| v.as_u64())
        .map(|v| v as u32)
}
