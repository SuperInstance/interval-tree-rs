//! The interval tree data structure.
//!
//! An augmented BST (binary search tree) where each node stores an interval
//! and the maximum endpoint in its subtree. This enables efficient stabbing
//! and range queries.

use std::cmp::Ordering;

use crate::node::{InvertedInterval, Node};

/// An interval tree backed by a BST augmented with max-endpoint values.
///
/// Supports insert, delete, stabbing query (point containment), range query,
/// and overlap detection. All operations work with closed intervals `[low, high]`.
///
/// # Type Parameters
///
/// - `T` — The value type associated with each interval.
///
/// # Examples
///
/// ```
/// use interval_tree_rs::IntervalTree;
///
/// let mut tree: IntervalTree<&str> = IntervalTree::new();
/// tree.insert(1, 5, "a").unwrap();
/// tree.insert(3, 8, "b").unwrap();
/// tree.insert(10, 15, "c").unwrap();
///
/// assert_eq!(tree.len(), 3);
/// assert!(!tree.is_empty());
/// ```
#[derive(Debug, Clone)]
pub struct IntervalTree<T> {
    pub(crate) root: Option<Box<InternalNode<T>>>,
    len: usize,
}

#[derive(Debug, Clone)]
pub(crate) struct InternalNode<T> {
    pub(crate) data: Node<T>,
    pub(crate) left: Option<Box<InternalNode<T>>>,
    pub(crate) right: Option<Box<InternalNode<T>>>,
    /// Height of this subtree; kept within one between siblings (AVL).
    height: u8,
}

impl<T> InternalNode<T> {
    pub(crate) fn max(&self) -> i64 {
        self.data.max
    }

    pub(crate) fn update_max(&mut self) {
        self.data.update_max(
            self.left.as_ref().map(|l| l.max()),
            self.right.as_ref().map(|r| r.max()),
        );
        self.height = 1 + height(&self.left).max(height(&self.right));
    }
}

fn height<T>(node: &Option<Box<InternalNode<T>>>) -> u8 {
    node.as_ref().map_or(0, |n| n.height)
}

fn rotate_right<T>(mut node: Box<InternalNode<T>>) -> Box<InternalNode<T>> {
    let Some(mut top) = node.left.take() else {
        return node;
    };
    node.left = top.right.take();
    node.update_max();
    top.right = Some(node);
    top.update_max();
    top
}

fn rotate_left<T>(mut node: Box<InternalNode<T>>) -> Box<InternalNode<T>> {
    let Some(mut top) = node.right.take() else {
        return node;
    };
    node.right = top.left.take();
    node.update_max();
    top.left = Some(node);
    top.update_max();
    top
}

/// Refresh `max` and `height`, and rotate if one side is two levels taller.
fn rebalance<T>(mut node: Box<InternalNode<T>>) -> Box<InternalNode<T>> {
    node.update_max();
    let (l, r) = (height(&node.left), height(&node.right));
    if l > r + 1 {
        node.left = node.left.take().map(|c| {
            if height(&c.right) > height(&c.left) {
                rotate_left(c)
            } else {
                c
            }
        });
        rotate_right(node)
    } else if r > l + 1 {
        node.right = node.right.take().map(|c| {
            if height(&c.left) > height(&c.right) {
                rotate_right(c)
            } else {
                c
            }
        });
        rotate_left(node)
    } else {
        node
    }
}

impl<T> IntervalTree<T> {
    /// Create a new empty interval tree.
    ///
    /// # Examples
    ///
    /// ```
    /// use interval_tree_rs::IntervalTree;
    ///
    /// let tree: IntervalTree<i32> = IntervalTree::new();
    /// assert!(tree.is_empty());
    /// ```
    pub fn new() -> Self {
        Self {
            root: None,
            len: 0,
        }
    }

    /// Returns the number of intervals in the tree.
    pub fn len(&self) -> usize {
        self.len
    }

    /// Returns `true` if the tree contains no intervals.
    pub fn is_empty(&self) -> bool {
        self.len == 0
    }

    /// Insert the interval `[low, high]`. O(log n).
    ///
    /// # Errors
    ///
    /// [`InvertedInterval`] if `low > high`; the tree is unchanged.
    pub fn insert(&mut self, low: i64, high: i64, value: T) -> Result<(), InvertedInterval> {
        let node = Node::new(low, high, value)?;
        self.len += 1;
        self.root = Some(Self::insert_node(self.root.take(), node));
        Ok(())
    }

    // Ordered by (low, high). Equal keys go right.
    fn insert_node(current: Option<Box<InternalNode<T>>>, node: Node<T>) -> Box<InternalNode<T>> {
        match current {
            None => Box::new(InternalNode {
                data: node,
                left: None,
                right: None,
                height: 1,
            }),
            Some(mut curr) => {
                if (node.low, node.high) < (curr.data.low, curr.data.high) {
                    curr.left = Some(Self::insert_node(curr.left.take(), node));
                } else {
                    curr.right = Some(Self::insert_node(curr.right.take(), node));
                }
                rebalance(curr)
            }
        }
    }

    /// Remove one interval equal to `[low, high]` and return its value, or
    /// `None` if there is none. If several are equal, which one goes is not
    /// specified. O(log n).
    pub fn delete(&mut self, low: i64, high: i64) -> Option<T> {
        let mut result = None;
        self.root = Self::delete_node(self.root.take(), (low, high), &mut result);
        if result.is_some() {
            self.len -= 1;
        }
        result
    }

    fn delete_node(
        current: Option<Box<InternalNode<T>>>,
        key: (i64, i64),
        found: &mut Option<T>,
    ) -> Option<Box<InternalNode<T>>> {
        let mut curr = current?;
        match key.cmp(&(curr.data.low, curr.data.high)) {
            Ordering::Less => curr.left = Self::delete_node(curr.left.take(), key, found),
            Ordering::Greater => curr.right = Self::delete_node(curr.right.take(), key, found),
            Ordering::Equal => {
                let InternalNode {
                    data, left, right, ..
                } = *curr;
                *found = Some(data.value);
                return match (left, right) {
                    (child, None) | (None, child) => child,
                    (left, Some(right)) => {
                        let (rest, mut successor) = Self::extract_min(right);
                        successor.left = left;
                        successor.right = rest;
                        Some(rebalance(successor))
                    }
                };
            }
        }
        Some(rebalance(curr))
    }

    fn extract_min(
        mut node: Box<InternalNode<T>>,
    ) -> (Option<Box<InternalNode<T>>>, Box<InternalNode<T>>) {
        match node.left.take() {
            None => (node.right.take(), node),
            Some(left) => {
                let (rest, min_node) = Self::extract_min(left);
                node.left = rest;
                (Some(rebalance(node)), min_node)
            }
        }
    }

    /// Collect all intervals into a vector (in-order traversal).
    ///
    /// Returns references to the stored nodes, sorted by low endpoint.
    pub fn intervals(&self) -> Vec<&Node<T>> {
        let mut result = Vec::new();
        Self::collect_intervals(&self.root, &mut result);
        result
    }

    fn collect_intervals<'a>(node: &'a Option<Box<InternalNode<T>>>, result: &mut Vec<&'a Node<T>>) {
        if let Some(n) = node {
            Self::collect_intervals(&n.left, result);
            result.push(&n.data);
            Self::collect_intervals(&n.right, result);
        }
    }
}

impl<T: Clone> IntervalTree<T> {
    /// Collect all interval values into a vector (in-order traversal).
    pub fn values(&self) -> Vec<T> {
        self.intervals().iter().map(|n| n.value.clone()).collect()
    }
}

impl<T> Default for IntervalTree<T> {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod balance_tests {
    use super::*;

    // Returns (height, max) after checking both, and the balance, at every node.
    fn check<T>(node: &Option<Box<InternalNode<T>>>) -> (u8, i64) {
        let Some(n) = node else { return (0, i64::MIN) };
        let (lh, lm) = check(&n.left);
        let (rh, rm) = check(&n.right);
        assert!(lh.abs_diff(rh) <= 1, "unbalanced");
        assert_eq!(n.height, 1 + lh.max(rh));
        assert_eq!(n.data.max, n.data.high.max(lm).max(rm));
        (n.height, n.data.max)
    }

    #[test]
    fn stays_balanced_through_inserts_and_deletes() {
        let mut tree = IntervalTree::new();
        for i in 0..2000 {
            tree.insert(i, i + 3, ()).unwrap();
        }
        assert!(check(&tree.root).0 <= 16);
        for i in (0..2000).step_by(3) {
            assert!(tree.delete(i, i + 3).is_some());
            check(&tree.root);
        }
    }
}
