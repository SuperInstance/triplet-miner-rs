//! Regression tests for faults in 0.1.0.
use triplet_miner::distance::*;
use triplet_miner::evaluation::evaluate_triplets;
use triplet_miner::*;

fn strings(v: &[&str]) -> Vec<String> {
    v.iter().map(|s| s.to_string()).collect()
}

#[test]
fn anchor_and_positive_are_never_negatives() {
    let c = strings(&["fix the bug", "Fix the bug.", "fix the issue", "read docs"]);
    for s in [MiningStrategy::HardNegative, MiningStrategy::Random] {
        let got = select_negatives("fix the bug", "fix the issue", &c, s, 9);
        assert_eq!(got.len(), 1, "{s:?} {got:?}");
        assert_eq!(got[0].0, "read docs");
    }
}

#[test]
fn random_is_not_just_the_first_n() {
    let c: Vec<String> = (0..50).map(|i| format!("text {i:03}")).collect();
    let mut seen = std::collections::HashSet::new();
    for _ in 0..20 {
        for (t, _) in select_negatives("a b c", "d e f", &c, MiningStrategy::Random, 3) {
            seen.insert(t);
        }
    }
    assert!(seen.len() > 3, "{seen:?}");
}

#[test]
fn what_cannot_be_measured_is_not_zero() {
    assert!(euclidean(&[1.0, 2.0], &[1.0]).is_nan());
    assert!(manhattan(&[], &[]).is_nan());
    assert!(cosine_similarity(&[0.0], &[1.0]).is_nan());
    assert!(evaluate_triplets(&[], &[]).separation.is_nan());
    assert!(evaluate_triplets(&[1.0, 1.0], &[0.0]).separation.is_nan());
}

#[test]
fn filter_checks_the_negative_and_keeps_distinct_triplets() {
    let f = QualityFilter::new();
    let (a, b) = ("a".repeat(30), "b".repeat(30));
    let t = [
        Triplet::new(&a, &b, "c".repeat(30)),
        Triplet::new(&a, &b, "d".repeat(30)),
        Triplet::new(&a, &b, "x"),
    ];
    assert_eq!(f.filter(&t).len(), 2);
    let nan = Triplet::new(&a, &b, "c".repeat(30)).with_similarity(f64::NAN);
    assert_eq!(f.score(&nan), 0.0);
}
