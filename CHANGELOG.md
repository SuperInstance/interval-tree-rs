# Changelog

## 0.2.0

- The tree is now balanced (AVL). Before, sorted input built a linked list: operations were O(n) and could overflow the stack.
- `delete` no longer leaks the removed node, and uses no `unsafe`.
- `insert`, `Node::new`, `range_query`, `range_count`, `contained_within`, `containing`, `find_overlapping` and `has_overlap` return `Result`; a reversed interval or range is `InvertedInterval` instead of a panic or an odd answer.
- Intervals are listed in order of `(low, high)`.
- Licence is MIT.
