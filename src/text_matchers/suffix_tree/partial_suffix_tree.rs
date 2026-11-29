use std::{collections::HashMap, hash::Hash};

use crate::{ensures, requires, text_matchers::suffix_tree::{SuffixTree, suffix_tree::STChild}};

pub(super) struct PSTChild<T: Eq + Hash + Copy> {
    pub(super) slice: (usize, Option<usize>),
    pub(super) subtree: PartialSuffixTree<T>,
}

pub(super) struct PartialSuffixTree<T: Eq + Hash + Copy> {
    pub(super) children: HashMap<T, PSTChild<T>>,
    pub(super) suffix_index: Option<Option<usize>>,
    pub(super) suffix_link: Option<*mut PartialSuffixTree<T>>,
}

#[cfg(debug_assertions)]
impl<T: Eq + Hash + Copy> PartialSuffixTree<T> {
    pub fn is_consistent_with(&self, text_prefix: &[T]) -> bool {
        use std::{collections::HashSet};

        if self.children.len() < 2 && self.children.len() != text_prefix.len() {
            return false;
        }

        let mut missing_indices: HashSet<usize> = (0..=text_prefix.len()).collect();
        let mut stack: Vec<(Vec<(usize, usize)>, _, _)> = self.children.iter().map(|(c, child)| (Vec::new(), c, child)).collect();

        while let Some((p_slices, c, child)) = stack.pop() {
            let child_slice_1 = child.slice.1.unwrap_or(text_prefix.len());

            if !(0 < child.slice.0 && child.slice.0 < child_slice_1 && child_slice_1 <= text_prefix.len()) {
                return false;
            }

            if c != &text_prefix[child.slice.0] {
                return false;
            }

            if child.subtree.children.len() == 1 {
                return false;
            }

            stack.extend(child.subtree.children.iter().map(|(subc, subchild)| ({
                let mut sub_p_slices = p_slices.clone();
                sub_p_slices.push((child.slice.0, child_slice_1));
                sub_p_slices
            }, subc, subchild)));

            if let Some(wrapped_si) = child.subtree.suffix_index {
                let suffix_index = wrapped_si.unwrap_or(text_prefix.len());

                if !missing_indices.remove(&suffix_index) {
                    return false;
                }

                let mut i = suffix_index;
                for p_slice in p_slices {
                    let slice_size = p_slice.1 - p_slice.0;

                    if i + slice_size > text_prefix.len() {
                        return false;
                    }

                    if &text_prefix[i..(i + slice_size)] != &text_prefix[p_slice.0..p_slice.1] {
                        return false;
                    }

                    i += slice_size;
                }

                if i != text_prefix.len() {
                    return false;
                }
            }
        }

        if !missing_indices.is_empty() {
            return false;
        }

        true
    }
}

impl<T: Eq + Hash + Copy> PartialSuffixTree<T> {
    pub fn init(first_char: T) -> Self {
        let mut init_child_node = PartialSuffixTree {
            children: HashMap::new(),
            suffix_index: Some(Some(0)),
            suffix_link: None,
        };
        let init_child_node_ptr = &raw mut init_child_node;

        let mut init_root_node_children = HashMap::new();
        init_root_node_children.insert(first_char, PSTChild {
            slice: (0, None),
            subtree: init_child_node,
        });
        let mut init_root_node = PartialSuffixTree {
            children: init_root_node_children,
            suffix_index: Some(None),
            suffix_link: None,
        };
        let init_root_node_ptr = &raw mut init_root_node;

        unsafe {
            (*init_child_node_ptr).suffix_link = Some(init_root_node_ptr);
        }

        ensures!(init_root_node.is_consistent_with(&[first_char]));

        init_root_node
    }

    pub fn into_suffix_tree(self, text: &[T]) -> SuffixTree<T> {
        requires!(self.is_consistent_with(text));

        let mut children = HashMap::new();

        for (ch, child) in self.children {
            children.insert(ch, STChild {
                slice: (child.slice.0, child.slice.1.unwrap_or(text.len())),
                subtree: child.subtree.into_suffix_tree(text),
            });
        }

        let suffix_tree = SuffixTree {
            children,
            suffix_index: self.suffix_index.map(|si| si.unwrap_or(text.len())),
        };

        ensures!(suffix_tree.is_consistent_with(text));
        
        suffix_tree
    }
}