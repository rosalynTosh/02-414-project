#[cfg(debug_assertions)]
use std::debug_assert;
use std::{collections::HashMap, fmt::Debug, hash::Hash};

use crate::{macros::requires, text_matchers::suffix_tree::partial_suffix_tree::PartialSuffixTree};

// A child of an inner node in a suffix tree.
#[derive(Debug)]
pub(crate) struct STChild<T: Eq + Hash + Copy> {
    pub(crate) slice: (usize, usize),
    pub(crate) child_node: Box<STNode<T>>,
}

// A node in a suffix tree.
#[derive(Debug)]
pub(crate) struct STNode<T: Eq + Hash + Copy> {
    pub(crate) children: HashMap<T, Box<STChild<T>>>,
    pub(crate) suffix_index: Option<usize>,
}

/// A suffix tree.
#[derive(Debug)]
pub struct SuffixTree<T: Eq + Hash + Copy> {
    // The root node of the suffix tree.
    pub(crate) inner: Box<STNode<T>>,
}

impl<T: Eq + Hash + Copy> Drop for STNode<T> {
    fn drop(&mut self) {
        let mut stack = Vec::new();

        while let Some(key) = self.children.keys().next().copied() {
            stack.push(self.children.remove(&key).unwrap().child_node);
        }

        while let Some(mut node) = stack.pop() {
            while let Some(key) = node.children.keys().next().copied() {
                stack.push(node.children.remove(&key).unwrap().child_node);
            }
        }
    }
}

#[cfg(debug_assertions)]
impl<T: Eq + Hash + Copy + Debug> STNode<T> {
    // Asserts that a suffix tree node is a valid root node for the text given. Only available when compiling with debug
    // assertions. This is a rather slow function (it's linear-time in the number of child nodes), so it should never be
    // used unless debugging the suffix tree implementation.
    pub fn assert_consistent_with(&self, text: &[T]) {
        use std::{collections::HashSet};

        let mut missing_indices: HashSet<usize> = (0..=text.len()).collect();
        let mut stack: Vec<(Vec<(usize, usize)>, &STNode<T>)> = vec![(Vec::new(), self)];

        while let Some((p_slices, node)) = stack.pop() {
            let is_internal = node.children.len() != 0;

            for (c, child) in &node.children {
                if !(child.slice.0 < child.slice.1) {
                    panic!("Child {:?} of node {:?}: slice {:?} out of bounds (out of order, as hi bound resolves to {:?})", c, node as *const _, child.slice, child.slice.1);
                }

                if !(child.slice.1 <= text.len()) {
                    panic!("Child {:?} of node {:?}: slice {:?} out of bounds (max hi bound is {:?} inclusive)", c, node as *const _, child.slice, text.len());
                }

                if *c != text[child.slice.0] {
                    panic!("Child {:?} of node {:?}: child key inconsistent with text_prefix[child.slice.0 = {:?}] = {:?}", c, node as *const _, child.slice.0, text[child.slice.0]);
                }

                if child.child_node.children.len() == 1 && child.child_node.suffix_index.is_none() {
                    panic!("Child {:?} of node {:?}: unoptimized, has precisely 1 child node (and is not itself a suffix)", c, node as *const _);
                }

                stack.push(({
                    let mut sub_p_slices = p_slices.clone();
                    sub_p_slices.push((child.slice.0, child.slice.1));
                    sub_p_slices
                }, &child.child_node));
            }

            if let Some(suffix_index) = node.suffix_index {
                if suffix_index > text.len() {
                    panic!("Node {:?}: suffix index out of bounds ({:?}, too high)", node as *const _, suffix_index);
                }

                if !missing_indices.remove(&suffix_index) {
                    panic!("Node {:?}: duplicate suffix index {:?}", node as *const _, suffix_index);
                }

                let mut i = suffix_index;
                for p_slice in p_slices {
                    let slice_size = p_slice.1 - p_slice.0;

                    if i + slice_size > text.len() {
                        panic!("Node {:?}: incorrect suffix index ({:?}, too low) or parent slices (sum too high)", node as *const _, suffix_index);
                    }

                    if text[i..(i + slice_size)] != text[p_slice.0..p_slice.1] {
                        panic!("Node {:?}: inconsistent suffix slices: text_prefix slice {:?}..{:?} is {:?}, but corresponding slice of suffix is {:?}", node as *const _, p_slice.0, p_slice.1, &text[p_slice.0..p_slice.1], &text[i..(i + slice_size)]);
                    }

                    i += slice_size;
                }

                // Guaranteed by check in loop above
                debug_assert!(i <= text.len());

                if i < text.len() {
                    panic!("Node {:?}: incorrect suffix index ({:?}, too high) or parent slices (sum too low)", node as *const _, suffix_index);
                }
            } else if !is_internal {
                panic!("Node {:?}: non-internal node not marked as a suffix", node as *const _);
            }
        }

        if !missing_indices.is_empty() {
            panic!("Missing suffix indices: {:?}", missing_indices);
        }
    }
}

#[cfg(debug_assertions)]
impl<T: Eq + Hash + Copy + Debug> SuffixTree<T> {
    // Asserts that a suffix tree is valid for the text given. Only available when compiling with debug assertions. This
    // is a rather slow function (it's linear-time in the number of child nodes), so it should never be used unless
    // debugging the partial suffix tree implementation.
    pub fn assert_consistent_with(&self, text: &[T]) {
        self.inner.assert_consistent_with(text);
    }
}

impl<T: Eq + Hash + Copy + Debug> SuffixTree<T> {
    /// Constructs a suffix tree from a text.
    /// 
    /// The slice must have a length greater than 0. Use [`SuffixTree::construct`] if you can't guarantee this condition
    /// is met.
    pub fn construct_unchecked(text: &[T]) -> SuffixTree<T> {
        let size = text.len();

        requires!(size > 0);

        let mut partial_suffix_tree = PartialSuffixTree::init(text[0]);

        for i in 1..text.len() {
            partial_suffix_tree.push(&text[0..=i]);
        }

        partial_suffix_tree.finalize(text);

        partial_suffix_tree.to_suffix_tree(text)
    }

    /// Constructs a suffix tree from a text.
    /// 
    /// Returns `None` if (and only if) the slice has length 0. You may use [`SuffixTree::construct_unchecked`] if you
    /// can guarantee the slice has a length greater than 0.
    pub fn construct(text: &[T]) -> Option<SuffixTree<T>> {
        let size = text.len();

        if size == 0 {
            return None;
        }

        Some(Self::construct_unchecked(text))
    }
}