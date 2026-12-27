# triplet-miner-rs

A pure Rust port of [triplet-miner](https://github.com/SuperInstance/triplet-miner) — metric learning triplet mining with semi-hard mining, distance computation, and quality filtering.

## Features

- **Triplet data structure** — (anchor, positive, negative) with serialization
- **Mining strategies** — Random, Hard Negative, Semi-Hard (Domain-Aware is the same as Hard Negative)
- **Text similarity** — Jaccard similarity over words of three or more bytes
- **Quality filtering** — Length checks, deduplication, scoring
- **Distance metrics** — Euclidean, cosine, Manhattan for embedding vectors
- **Evaluation** — Triplet quality metrics (separation, avg similarities)

## Usage

```rust
use triplet_miner::{distance, select_negatives, MiningStrategy, Triplet};

let t = Triplet::new("fix bug in parser", "fix parsing error", "update readme");
let candidates = vec!["unrelated".to_string(), "fix leak".to_string()];
let negs = select_negatives("fix bug", "fix issue", &candidates, MiningStrategy::HardNegative, 2);
assert_eq!(negs[0].0, "fix leak");

let d = distance::euclidean(&[1.0, 2.0], &[3.0, 4.0]);
```

## License

MIT
