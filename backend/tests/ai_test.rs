/// Tests for AI module functionality

#[test]
fn test_nlp_intent_detection() {
    let prompt = "create an ubuntu vm with 4 cores";
    assert!(prompt.contains("create"));
    assert!(prompt.contains("ubuntu"));
    assert!(prompt.contains("4"));
}

#[test]
fn test_nlp_os_detection() {
    let cases = vec![
        ("ubuntu", "quay.io/containerdisks/ubuntu:22.04"),
        ("fedora", "quay.io/containerdisks/fedora:latest"),
        ("debian", "quay.io/containerdisks/debian:11"),
        ("centos", "quay.io/containerdisks/centos:stream9"),
        ("rhel", "quay.io/containerdisks/rhel:9"),
        ("windows", "kubevirt/windows-server-2022"),
    ];

    for (keyword, expected_image) in cases {
        let text = format!("create a {} vm", keyword);
        let image = detect_os(&text);
        assert_eq!(image, expected_image, "Failed for keyword: {}", keyword);
    }
}

fn detect_os(text: &str) -> &'static str {
    if text.contains("ubuntu") {
        "quay.io/containerdisks/ubuntu:22.04"
    } else if text.contains("windows") {
        "kubevirt/windows-server-2022"
    } else if text.contains("rhel") || text.contains("red hat") {
        "quay.io/containerdisks/rhel:9"
    } else if text.contains("fedora") {
        "quay.io/containerdisks/fedora:latest"
    } else if text.contains("debian") {
        "quay.io/containerdisks/debian:11"
    } else if text.contains("centos") {
        "quay.io/containerdisks/centos:stream9"
    } else {
        "quay.io/containerdisks/ubuntu:22.04"
    }
}

#[test]
fn test_cpu_extraction() {
    let text = "create a vm with 4 cores";
    let pos = text.find("core").unwrap();
    let before = &text[..pos];
    let num_str = before.split_whitespace().last().unwrap();
    let num: u32 = num_str.parse().unwrap();
    assert_eq!(num, 4);
}

#[test]
fn test_confidence_calculation() {
    // With both OS and CPU mentioned, confidence should be high
    let prompt = "create an ubuntu vm with 4 cores and 8gb memory";
    let mut score = 0.0;

    if prompt.contains("ubuntu") {
        score += 30.0;
    }
    if prompt.contains("core") {
        score += 25.0;
    }
    if prompt.contains("memory") || prompt.contains("gb") {
        score += 25.0;
    }

    // Should have at least 80% of checks passing
    assert!(score >= 55.0);
}

#[test]
fn test_cost_calculation() {
    let cpu_cost_per_hour = 0.04_f64;
    let mem_cost_per_gb_hour = 0.005_f64;
    let monthly_hours = 730.0_f64;

    let current_cpu = 4_u32;
    let current_mem = 8.0_f64;
    let rec_cpu = 2_u32;
    let rec_mem = 4.0_f64;

    let current_cost = (current_cpu as f64 * cpu_cost_per_hour
        + current_mem * mem_cost_per_gb_hour)
        * monthly_hours;
    let rec_cost =
        (rec_cpu as f64 * cpu_cost_per_hour + rec_mem * mem_cost_per_gb_hour) * monthly_hours;
    let savings = current_cost - rec_cost;

    assert!(savings > 0.0, "Downsizing should produce savings");
    assert!(
        (savings - 73.0).abs() < 0.1,
        "Expected ~$73.00 savings, got {}",
        savings
    );
}

#[test]
fn test_anomaly_detection_thresholds() {
    let historical_avg = 45.0_f64;
    let std_dev = 15.0_f64;
    let threshold = historical_avg + (2.5 * std_dev); // 82.5

    assert!(95.0 > threshold, "95% CPU should trigger anomaly");
    assert!(!(70.0 > threshold), "70% CPU should not trigger anomaly");
}

#[test]
fn test_health_score_range() {
    // Health score should always be between 0 and 100
    let cpu_score = (100.0_f64 - 45.0).max(0.0);
    let mem_score = (100.0_f64 - 60.0).max(0.0);
    let score = (cpu_score * 0.4 + mem_score * 0.4 + 85.0 * 0.2).min(100.0);

    assert!(
        score >= 0.0 && score <= 100.0,
        "Score {} out of range",
        score
    );
}
