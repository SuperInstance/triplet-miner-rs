//! Mining strategies for selecting negatives.

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum MiningStrategy {
    Random,
    HardNegative,
    SemiHard,
    /// The same as `HardNegative`: this crate has no domain information.
    DomainAware,
}

fn token_set(text: &str) -> std::collections::HashSet<String> {
    text.split(|c: char| !c.is_alphanumeric())
        // Words of fewer than three bytes are ignored.
        .filter(|w| w.len() > 2)
        .map(|w| w.to_lowercase())
        .collect()
}

/// Jaccard similarity between two texts.
pub fn jaccard(a: &str, b: &str) -> f64 {
    let sa = token_set(a);
    let sb = token_set(b);
    if sa.is_empty() && sb.is_empty() {
        return 0.0;
    }
    let inter = sa.intersection(&sb).count() as f64;
    let union = sa.union(&sb).count() as f64;
    if union == 0.0 {
        0.0
    } else {
        inter / union
    }
}

/// Compute text similarity (Jaccard-based).
pub fn compute_similarity(a: &str, b: &str) -> f64 {
    jaccard(a, b)
}

/// Select negative candidates according to the given strategy. Returns (candidate, similarity_to_anchor).
///
/// A candidate that is the anchor or the positive (the same text, or the same
/// set of words) is never returned. `Random` differs from call to call; use
/// [`select_negatives_seeded`] to repeat a sample.
pub fn select_negatives(
    anchor: &str,
    positive: &str,
    candidates: &[String],
    strategy: MiningStrategy,
    n: usize,
) -> Vec<(String, f64)> {
    use std::hash::{BuildHasher, Hasher};
    let seed = std::collections::hash_map::RandomState::new()
        .build_hasher()
        .finish();
    select_negatives_seeded(anchor, positive, candidates, strategy, n, seed)
}

/// [`select_negatives`] with the seed for `Random` given. Other strategies
/// ignore it.
pub fn select_negatives_seeded(
    anchor: &str,
    positive: &str,
    candidates: &[String],
    strategy: MiningStrategy,
    n: usize,
    mut seed: u64,
) -> Vec<(String, f64)> {
    let (anchor_words, positive_words) = (token_set(anchor), token_set(positive));
    let mut scored: Vec<(String, f64)> = candidates
        .iter()
        .filter(|c| {
            let words = token_set(c);
            let same = !words.is_empty() && (words == anchor_words || words == positive_words);
            c.as_str() != anchor && c.as_str() != positive && !same
        })
        .map(|c| (c.clone(), compute_similarity(anchor, c)))
        .collect();

    match strategy {
        MiningStrategy::Random => {
            // Partial Fisher-Yates with a SplitMix64 generator.
            for i in 0..n.min(scored.len()) {
                seed = seed.wrapping_add(0x9E37_79B9_7F4A_7C15);
                let mut z = seed;
                z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
                z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
                let pick = i + ((z ^ (z >> 31)) % (scored.len() - i) as u64) as usize;
                scored.swap(i, pick);
            }
        }
        MiningStrategy::SemiHard => {
            let pos_sim = compute_similarity(anchor, positive);
            scored.retain(|(_, s)| *s > 0.0 && *s < pos_sim);
            scored.sort_by(|a, b| b.1.total_cmp(&a.1));
        }
        MiningStrategy::HardNegative | MiningStrategy::DomainAware => {
            scored.sort_by(|a, b| b.1.total_cmp(&a.1));
        }
    }
    scored.truncate(n);
    scored
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn test_jaccard_same() {
        assert!((jaccard("hello world", "hello world") - 1.0).abs() < 0.01);
    }
    #[test]
    fn test_jaccard_disjoint() {
        assert!(jaccard("aaa bbb", "ccc ddd") < 0.01);
    }
    #[test]
    fn test_hard() {
        let cands: Vec<String> = vec![
            "unrelated thing".into(),
            "fix bug leak".into(),
            "hello there".into(),
        ];
        let r = select_negatives(
            "fix bug",
            "fix issue",
            &cands,
            MiningStrategy::HardNegative,
            2,
        );
        assert_eq!(r.len(), 2);
    }
}
