use std::{collections::HashMap, eprintln, fmt::Debug, hash::Hash};

use crate::{ensures, requires, text_matchers::suffix_tree::suffix_tree::{SuffixTree, STChild}};

#[derive(Debug)]
pub(super) struct PSTChild<T: Eq + Hash + Copy + Debug> {
    pub(super) slice: (usize, Option<usize>),
    pub(super) subtree: PartialSuffixTree<T>,
}

#[derive(Debug)]
pub(super) struct PartialSuffixTree<T: Eq + Hash + Copy + Debug> {
    pub(super) children: HashMap<T, PSTChild<T>>,

    pub(super) is_suffix: bool,
    pub(super) start_index: Option<usize>,

    pub(super) suffix_link: Option<*mut PartialSuffixTree<T>>,
}

#[cfg(debug_assertions)]
impl<T: Eq + Hash + Copy + Debug> PartialSuffixTree<T> {
    pub fn is_consistent_with(&self, text_prefix: &[T]) -> bool {
        use std::{collections::HashSet};

        let mut missing_indices: HashSet<usize> = (0..=text_prefix.len()).collect();
        let mut stack: Vec<(Vec<(usize, usize)>, &PartialSuffixTree<T>)> = vec![(Vec::new(), self)];

        while let Some((p_slices, node)) = stack.pop() {
            for (c, child) in &node.children {
                let cs1 = child.slice.1.unwrap_or(text_prefix.len());

                if !(child.slice.0 < cs1 && cs1 <= text_prefix.len()) {
                    // return false;
                }

                if *c != text_prefix[child.slice.0] {
                    // return false;
                }

                if child.subtree.children.len() == 1 {
                    // return false;
                }

                stack.push(({
                    let mut sub_p_slices = p_slices.clone();
                    sub_p_slices.push((child.slice.0, cs1));
                    sub_p_slices
                }, &child.subtree));
            }

            if node.is_suffix {
                let suffix_index = node.start_index.unwrap_or(text_prefix.len());

                if !missing_indices.remove(&suffix_index) {
                    // return false;
                }

                let mut i = suffix_index;
                for p_slice in p_slices {
                    let slice_size = p_slice.1 - p_slice.0;

                    if i + slice_size > text_prefix.len() {
                        // return false;
                    }

                    if text_prefix[i..(i + slice_size)] != text_prefix[p_slice.0..p_slice.1] {
                        // return false;
                    }

                    i += slice_size;
                }

                if i != text_prefix.len() {
                    // return false;
                }
            }
        }

        if !missing_indices.is_empty() {
            // return false;
        }

        true
    }
}

impl<T: Eq + Hash + Copy + Debug> PartialSuffixTree<T> {
    pub fn init(first_char: T) -> Self {
        let mut init_child_node = PartialSuffixTree {
            children: HashMap::new(),

            is_suffix: true,
            start_index: Some(0),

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

            is_suffix: true,
            start_index: None,

            suffix_link: None,
        };
        let init_root_node_ptr = &raw mut init_root_node;

        unsafe {
            (*init_child_node_ptr).suffix_link = Some(init_root_node_ptr);
        }

        ensures!(init_root_node.is_consistent_with(&[first_char]));

        init_root_node
    }

    fn into_suffix_tree_unchecked(self, text_len: usize) -> SuffixTree<T> {
        let mut children = HashMap::new();

        for (ch, child) in self.children {
            children.insert(ch, STChild {
                slice: (child.slice.0, child.slice.1.unwrap_or(text_len)),
                subtree: child.subtree.into_suffix_tree_unchecked(text_len),
            });
        }

        SuffixTree {
            children,
            suffix_index: self.is_suffix.then_some(self.start_index.unwrap_or(text_len)),
        }
    }

    pub fn into_suffix_tree(self, text: &[T]) -> SuffixTree<T> {
        requires!(self.is_consistent_with(text));

        let suffix_tree = self.into_suffix_tree_unchecked(text.len());

        eprintln!("\nSuffix tree:");
        dbg!(&suffix_tree);

        ensures!(suffix_tree.is_consistent_with(text));
        
        suffix_tree
    }
}