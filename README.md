# interval-tree-rs

[![crates.io](https://img.shields.io/crates/v/interval-tree-rs.svg)](https://crates.io/crates/interval-tree-rs)

An interval tree data structure implemented in pure Rust with no external dependencies.

## Features

- **Insert/Delete** — O(log n) insertion and removal (the tree is kept balanced, so sorted input is fine)
- **Stabbing Query** — Find all intervals containing a point
- **Range Query** — Find all intervals overlapping a range
- **Overlap Detection** — Find all pairs of overlapping intervals
- **Contained/Containing** — Find intervals within or enclosing a range
- Balanced (AVL) search tree with max-endpoint pruning for queries
- A reversed interval or range (`low > high`) is returned as an error, not a panic

Listing all overlapping pairs costs as much as there are pairs, which can be quadratic.

## Usage

```rust
use interval_tree_rs::IntervalTree;

let mut tree = IntervalTree::new();
tree.insert(1, 5, "a").unwrap();
tree.insert(3, 8, "b").unwrap();
tree.insert(10, 15, "c").unwrap();

// Stabbing query
let containing = tree.stabbing_query(4);
assert_eq!(containing.len(), 2);

// Range query
let overlapping = tree.range_query(4, 12).unwrap();
assert_eq!(overlapping.len(), 3);

// Delete
tree.delete(1, 5);
assert_eq!(tree.len(), 2);
```

## Installation

```toml
[dependencies]
interval-tree-rs = "0.2"
```

## Limitations

This is a 0.x research-grade crate: the API may change between minor versions, and it has not been independently audited. Where results are numerical, they are computed in floating point with tolerances, so validate against your own references before relying on them in production.

## License

MIT
