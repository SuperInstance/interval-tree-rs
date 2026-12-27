fn main() {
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
}
