use std::hash::Hash;

use crate::{text_matcher::TextMatcher, text_matcher_unit_tests, text_matchers::suffix_tree::{construct::construct_suffix_tree, suffix_tree::SuffixTree}};

pub struct SuffixTreeMatcher<'t, T: Eq + Hash + Copy> {
    text: &'t [T],
    suffix_tree: SuffixTree<T>,
}

pub struct SuffixTreeIndexIterator<'m, 'p, 't, T: Eq + Hash + Copy> {
    matcher: &'m SuffixTreeMatcher<'t, T>,
    pattern: &'p [T],
    traversal_stack: Vec<&'m SuffixTree<T>>,
}

impl<'m, 'p, 't, T: Eq + Hash + Copy> Iterator for SuffixTreeIndexIterator<'m, 'p, 't, T> {
    type Item = usize;

    fn next(&mut self) -> Option<Self::Item> {
        loop {
            match self.traversal_stack.pop() {
                Some(suffix_tree) => {
                    self.traversal_stack.extend(suffix_tree.children.values().map(|child| &child.subtree));

                    if let Some(suffix_index) = suffix_tree.suffix_index {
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

impl<'t, T: Eq + Hash + Copy> TextMatcher<'t, T> for SuffixTreeMatcher<'t, T> {
    type IndexIterator<'i, 'p> = SuffixTreeIndexIterator<'i, 'p, 't, T> where Self: 'i, T: 'p;

    fn from_text(text: &'t [T]) -> Option<SuffixTreeMatcher<'t, T>> {
        Some(SuffixTreeMatcher {
            text,
            suffix_tree: construct_suffix_tree(text),
        })
    }

    fn find_indices_of<'i, 'p>(&'i self, pattern: &'p [T]) -> Self::IndexIterator<'i, 'p> {
        let mut suffix_tree: &SuffixTree<T> = &self.suffix_tree;
        let mut p: usize = 0;

        while p < pattern.len() {
            match suffix_tree.children.get(&pattern[p]) {
                Some(child) => {
                    let slice_size = Ord::min(child.slice.1 - child.slice.0, pattern.len() - p);

                    if self.text[child.slice.0..(child.slice.0 + slice_size)] != pattern[p..(p + slice_size)] {
                        // No matches
                        return SuffixTreeIndexIterator {
                            matcher: self,
                            pattern,
                            traversal_stack: Vec::new(),
                        };
                    }

                    suffix_tree = &child.subtree;
                    p += slice_size;
                }
                None => {
                    // No matches
                    return SuffixTreeIndexIterator {
                        matcher: self,
                        pattern,
                        traversal_stack: Vec::new(),
                    };
                }
            }
        }

        return SuffixTreeIndexIterator {
            matcher: self,
            pattern,
            traversal_stack: vec![suffix_tree],
        };
    }
}

text_matcher_unit_tests!(SuffixTreeMatcher);