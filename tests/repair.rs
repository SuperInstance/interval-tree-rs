use interval_tree_rs::IntervalTree;

#[test]
fn sorted_input_does_not_overflow_the_stack() {
    let worker = std::thread::Builder::new()
        .stack_size(256 * 1024)
        .spawn(|| {
            let mut tree = IntervalTree::new();
            for i in 0..20_000 {
                tree.insert(i, i + 1, i).unwrap();
            }
            assert_eq!(tree.stabbing_query(10_000).len(), 2);
        });
    worker.unwrap().join().unwrap();
}

#[test]
fn reversed_input_is_an_error() {
    let mut tree: IntervalTree<()> = IntervalTree::new();
    assert!(tree.insert(5, 1, ()).is_err());
    assert!(tree.range_query(5, 1).is_err());
    assert!(tree.has_overlap(5, 1).is_err());
    assert!(tree.is_empty());
}

#[test]
fn matches_a_plain_list() {
    let mut seed = 7u64;
    let mut next = move |n: u64| {
        seed = seed.wrapping_mul(6364136223846793005).wrapping_add(1);
        ((seed >> 33) % n) as i64
    };
    for _ in 0..300 {
        let mut tree = IntervalTree::new();
        let mut list: Vec<(i64, i64)> = Vec::new();
        for step in 0..120 {
            let low = next(30);
            let high = low + next(10);
            if next(3) == 0 && !list.is_empty() {
                let (l, h) = list.swap_remove(next(list.len() as u64) as usize);
                assert_eq!(tree.delete(l, h), Some((l, h)));
            } else {
                tree.insert(low, high, (low, high)).unwrap();
                list.push((low, high));
            }
            assert_eq!(tree.len(), list.len());
            if step % 7 != 0 {
                continue;
            }
            list.sort();
            let got = |v: Vec<&interval_tree_rs::Node<(i64, i64)>>| {
                v.iter().map(|n| n.value).collect::<Vec<_>>()
            };
            let want = |f: &dyn Fn(i64, i64) -> bool| {
                list.iter()
                    .copied()
                    .filter(|&(l, h)| f(l, h))
                    .collect::<Vec<_>>()
            };
            let (a, p) = (next(35), next(35));
            let b = a + next(10);
            let overlap = want(&|l, h| l <= b && a <= h);
            assert_eq!(got(tree.stabbing_query(p)), want(&|l, h| l <= p && p <= h));
            assert_eq!(got(tree.range_query(a, b).unwrap()), overlap);
            assert_eq!(tree.range_count(a, b).unwrap(), overlap.len());
            assert_eq!(tree.has_overlap(a, b).unwrap(), !overlap.is_empty());
            assert_eq!(
                got(tree.contained_within(a, b).unwrap()),
                want(&|l, h| a <= l && h <= b)
            );
            assert_eq!(
                got(tree.containing(a, b).unwrap()),
                want(&|l, h| l <= a && b <= h)
            );
            let mut pairs = 0;
            for (i, x) in list.iter().enumerate() {
                pairs += list[i + 1..]
                    .iter()
                    .filter(|y| y.0 <= x.1 && x.0 <= y.1)
                    .count();
            }
            assert_eq!(tree.all_overlapping_pairs().len(), pairs);
        }
    }
}
