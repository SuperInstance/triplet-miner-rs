//! Quality filters for mined triplets.

use crate::triplet::Triplet;
use std::collections::HashSet;

/// Filter and score triplets by quality criteria.
pub struct QualityFilter {
    pub min_length: usize,
    pub max_length: usize,
    pub deduplicate: bool,
    pub min_quality: f64,
}

impl Default for QualityFilter {
    fn default() -> Self {
        Self::new()
    }
}

impl QualityFilter {
    pub fn new() -> Self {
        Self {
            min_length: 10,
            max_length: 50000,
            deduplicate: true,
            min_quality: 0.0,
        }
    }

    /// Compute a quality score (0.0 – 1.0) for a triplet.
    pub fn score(&self, t: &Triplet) -> f64 {
        if !t.similarity.is_finite() {
            return 0.0;
        }
        let mut s = 0.5;
        for text in [&t.anchor, &t.positive] {
            let len = text.len();
            if len < self.min_length || len > self.max_length {
                return 0.0;
            }
            if (50..=2000).contains(&len) {
                s += 0.1;
            } else if (20..=5000).contains(&len) {
                s += 0.05;
            }
        }
        if t.negative.len() < self.min_length || t.negative.len() > self.max_length {
            return 0.0;
        }
        s += (t.similarity * 0.2).min(0.2);
        if !t.metadata.is_empty() {
            s += 0.05;
        }
        s.clamp(0.0, 1.0)
    }

    /// Keep the triplets that pass: every text within the length bounds (in
    /// bytes), a finite similarity and a score of at least `min_quality`.
    /// With `deduplicate`, a repeat of the same three texts is dropped.
    pub fn filter(&self, triplets: &[Triplet]) -> Vec<Triplet> {
        let fits = |s: &str| (self.min_length..=self.max_length).contains(&s.len());
        let mut result = Vec::new();
        let mut seen = HashSet::new();
        for t in triplets {
            if !(fits(&t.anchor) && fits(&t.positive) && fits(&t.negative))
                || !t.similarity.is_finite()
            {
                continue;
            }
            // Written so that a NaN threshold lets nothing through.
            let good = self.score(t) >= self.min_quality;
            if !good {
                continue;
            }
            if self.deduplicate && !seen.insert((&t.anchor, &t.positive, &t.negative)) {
                continue;
            }
            result.push(t.clone());
        }
        result
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn test_filter() {
        let f = QualityFilter::new();
        let t = Triplet::new("a".repeat(50), "b".repeat(50), "c".repeat(50));
        assert!(f.score(&t) > 0.0);
    }
}
