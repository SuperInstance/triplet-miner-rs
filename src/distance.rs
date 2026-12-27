//! Distance computation for embeddings.
//!
//! Every function returns NaN when the answer is not defined: empty vectors,
//! vectors of different lengths, or (for cosine) a zero or infinite vector.

fn comparable(a: &[f64], b: &[f64]) -> bool {
    !a.is_empty() && a.len() == b.len()
}

fn largest(v: impl Iterator<Item = f64>) -> f64 {
    v.fold(
        0.0,
        |m, x| {
            if x.is_nan() {
                f64::NAN
            } else {
                m.max(x.abs())
            }
        },
    )
}

/// Euclidean distance between two vectors.
pub fn euclidean(a: &[f64], b: &[f64]) -> f64 {
    if !comparable(a, b) {
        return f64::NAN;
    }
    let diff = || a.iter().zip(b).map(|(x, y)| x - y);
    // Scale by the largest difference so squares do not overflow or vanish.
    let scale = largest(diff());
    if scale == 0.0 || !scale.is_finite() {
        return scale;
    }
    scale * diff().map(|d| (d / scale).powi(2)).sum::<f64>().sqrt()
}

/// Cosine similarity between two vectors.
pub fn cosine_similarity(a: &[f64], b: &[f64]) -> f64 {
    if !comparable(a, b) {
        return f64::NAN;
    }
    let (sa, sb) = (largest(a.iter().copied()), largest(b.iter().copied()));
    // A zero or infinite scale gives NaN below.
    let (mut dot, mut na, mut nb) = (0.0, 0.0, 0.0);
    for (x, y) in a.iter().zip(b) {
        let (x, y) = (x / sa, y / sb);
        dot += x * y;
        na += x * x;
        nb += y * y;
    }
    (dot / (na.sqrt() * nb.sqrt())).clamp(-1.0, 1.0)
}

/// Manhattan distance.
pub fn manhattan(a: &[f64], b: &[f64]) -> f64 {
    if !comparable(a, b) {
        return f64::NAN;
    }
    a.iter().zip(b).map(|(x, y)| (x - y).abs()).sum()
}
