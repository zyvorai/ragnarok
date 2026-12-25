// Copyright (c) 2026 ZyvorAI Labs Private Limited. All rights reserved.
// Proprietary software — see LICENSE in the repository root.
// https://zyvor.dev · info@zyvor.dev

//! Postgres migrations must not contain SQLite-only constructs. These run
//! without a database so they execute in normal CI (unlike `postgres_smoke`).

use std::fs;

#[test]
fn postgres_migrations_have_no_sqlite_isms() {
    let dir = concat!(env!("CARGO_MANIFEST_DIR"), "/migrations_postgres");
    let banned = ["datetime('now')", "AUTOINCREMENT", "strftime("];
    let mut offenders = Vec::new();
    for entry in fs::read_dir(dir).unwrap() {
        let path = entry.unwrap().path();
        if path.extension().and_then(|e| e.to_str()) != Some("sql") {
            continue;
        }
        let sql = fs::read_to_string(&path).unwrap();
        for b in banned {
            if sql.contains(b) {
                offenders.push(format!("{}: {}", path.display(), b));
            }
        }
    }
    assert!(
        offenders.is_empty(),
        "SQLite-only syntax in Postgres migrations: {offenders:?}"
    );
}
