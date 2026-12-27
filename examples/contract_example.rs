// Compile-verified copy of the CONTRACT.md example.
fn main() {
    use interval_tree_rs::IntervalTree;
    let mut tree = IntervalTree::new();
    tree.insert(1, 5, "a").unwrap(); tree.insert(3, 8, "b").unwrap();
    assert_eq!(tree.stabbing_query(4).len(), 2);
}
