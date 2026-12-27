# Changelog

## 0.2.0

- The anchor and positive are no longer returned as negatives.
- `Random` samples at random instead of returning the first `n`. New: `select_negatives_seeded`.
- Distances of empty or unequal vectors, cosine of a zero vector, and metrics of no scores are NaN instead of 0.
- `QualityFilter` applies the length bounds to the negative, refuses a non-finite similarity, and drops only repeats of all three texts.
- Removed the unused `sha2` dependency and the merge markers in the README.
