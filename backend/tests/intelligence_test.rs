// Copyright (c) 2026 ZyvorAI Labs Private Limited. All rights reserved.
// Proprietary software — see LICENSE in the repository root.
// https://zyvor.dev · info@zyvor.dev

use ragnarok::intelligence::engines::HypothesisEngine;
use ragnarok::intelligence::types::{EvidenceRef, RawSignal};

#[test]
fn hypothesis_engine_ranks_by_confidence() {
    let signals = vec![
        RawSignal {
            cause: "Low priority".to_string(),
            confidence: 0.4,
            evidence: vec![],
            source: "test".to_string(),
        },
        RawSignal {
            cause: "Node pressure".to_string(),
            confidence: 0.9,
            evidence: vec![EvidenceRef {
                kind: "node".to_string(),
                label: "test".to_string(),
                detail: serde_json::json!({}),
            }],
            source: "test".to_string(),
        },
    ];
    let ranked = HypothesisEngine::rank_signals(signals, 3);
    assert_eq!(ranked.len(), 2);
    assert_eq!(ranked[0].rank, 1);
    assert_eq!(ranked[0].cause, "Node pressure");
    assert!(ranked[0].confidence > ranked[1].confidence);
}

#[test]
fn hypotheses_to_recommendations_non_empty() {
    let hypotheses = HypothesisEngine::rank_signals(
        vec![RawSignal {
            cause: "PVC pending".to_string(),
            confidence: 0.8,
            evidence: vec![],
            source: "test".to_string(),
        }],
        1,
    );
    let recs = HypothesisEngine::hypotheses_to_recommendations(&hypotheses);
    assert!(!recs.is_empty());
    assert!(recs[0].title.contains("PVC"));
}
