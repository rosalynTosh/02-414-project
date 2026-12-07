use std::{fmt::Debug, hash::Hash};

use crate::{text_matcher::TextMatcher, text_matcher_unit_tests, text_matchers::suffix_tree::suffix_tree::{STNode, SuffixTree}};

/// Implements suffix tree construction and traversal as a [`TextMatcher`].
/// 
/// Takes `O(text.len())`-time to construct the matcher, `O(pattern.len())`-time to instantiate the match iterator, and
/// `O(1)` amortized time per index outputted.
/// 
/// Suffix trees, described in further detail in the documentation of [`SuffixTree`], 
pub struct SuffixTreeMatcher<'t, T: Eq + Hash + Copy + Debug> {
    text: &'t [T],
    suffix_tree: SuffixTree<T>,
}

/// An iterator over match indices returned by a [`SuffixTreeMatcher`]. The item type is [`usize`], representing the
/// number of characters preceding the match (or equivalently, the index of the first character in the match, if the
/// pattern is a non-empty string).
pub struct SuffixTreeIndexIterator<'m, T: Eq + Hash + Copy + Debug> {
    traversal_stack: Vec<&'m STNode<T>>,
}

impl<'m, 'p, 't, T: Eq + Hash + Copy + Debug> Iterator for SuffixTreeIndexIterator<'m, T> {
    type Item = usize;

    /// `O(1)` amortized; worst-case time for a single iteration can be up to `O(log(text.len()))` in the worst case scenario
    fn next(&mut self) -> Option<Self::Item> {
        loop {
            match self.traversal_stack.pop() {
                Some(node) => {
                    self.traversal_stack.extend(node.children.values().map(|child| &*child.child_node));

                    if let Some(suffix_index) = node.suffix_index {
                        return Some(suffix_index);
                    }
                }
                None => {
                    return None;
                }
            }
        }
    }
}

impl<'t, T: Eq + Hash + Copy + Debug> TextMatcher<'t, T> for SuffixTreeMatcher<'t, T> {
    type IndexIterator<'i, 'p> = SuffixTreeIndexIterator<'i, T> where Self: 'i, T: 'p;

    /// Makes no guarantees about when output will be `Some` or `None`. Takes `O(text.len())`-time, since it calls [`construct_suffix_tree`].
    fn from_text(text: &'t [T]) -> Option<SuffixTreeMatcher<'t, T>> {
        if text.len() == 0 {
            return None;
        }

        Some(SuffixTreeMatcher {
            text,
            suffix_tree: SuffixTree::construct(text),
        })
    }

    /// Takes `O(pattern.len())`-time to return an iterator.
    fn find_indices_of<'i, 'p>(&'i self, pattern: &'p [T]) -> Self::IndexIterator<'i, 'p> {
        let mut node: &STNode<T> = &self.suffix_tree.inner;
        let mut p: usize = 0;

        while p < pattern.len() {
            match node.children.get(&pattern[p]) {
                Some(child) => {
                    let slice_size = Ord::min(child.slice.1 - child.slice.0, pattern.len() - p);

                    if self.text[child.slice.0..(child.slice.0 + slice_size)] != pattern[p..(p + slice_size)] {
                        // No matches
                        return SuffixTreeIndexIterator {
                            traversal_stack: Vec::new(),
                        };
                    }

                    node = &child.child_node;
                    p += slice_size;
                }
                None => {
                    // No matches
                    return SuffixTreeIndexIterator {
                        traversal_stack: Vec::new(),
                    };
                }
            }
        }

        return SuffixTreeIndexIterator {
            traversal_stack: vec![node],
        };
    }
}

text_matcher_unit_tests!(SuffixTreeMatcher);