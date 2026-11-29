#[cfg(debug_assertions)]
use std::fmt::Debug;
use std::{collections::HashMap, hash::Hash};

#[derive(Debug)]
pub struct STChild<T: Eq + Hash + Copy + Debug> {
    pub slice: (usize, usize),
    pub subtree: SuffixTree<T>,
}

#[derive(Debug)]
pub struct SuffixTree<T: Eq + Hash + Copy + Debug> {
    pub children: HashMap<T, STChild<T>>,
    pub suffix_index: Option<usize>,
}

#[cfg(debug_assertions)]
impl<T: Eq + Hash + Copy + Debug> SuffixTree<T> {
    pub fn is_consistent_with(&self, text: &[T]) -> bool {
        use std::{collections::HashSet};

        let mut missing_indices: HashSet<usize> = (0..=text.len()).collect();
        let mut stack: Vec<(Vec<(usize, usize)>, &SuffixTree<T>)> = vec![(Vec::new(), self)];

        while let Some((p_slices, node)) = stack.pop() {
            for (c, child) in &node.children {
                if !(child.slice.0 < child.slice.1 && child.slice.1 <= text.len()) {
                    eprintln!("b");
                    return false;
                }

                if *c != text[child.slice.0] {
                    eprintln!("c");
                    return false;
                }

                if child.subtree.children.len() == 1 && child.subtree.suffix_index.is_none() {
                    eprintln!("d");
                    return false;
                }

                stack.push(({
                    let mut sub_p_slices = p_slices.clone();
                    sub_p_slices.push((child.slice.0, child.slice.1));
                    sub_p_slices
                }, &child.subtree));
            }

            if let Some(suffix_index) = node.suffix_index {
                if !missing_indices.remove(&suffix_index) {
                    eprintln!("e");
                    return false;
                }

                let mut i = suffix_index;
                for p_slice in p_slices {
                    let slice_size = p_slice.1 - p_slice.0;

                    if i + slice_size > text.len() {
                        eprintln!("f");
                        return false;
                    }

                    if text[i..(i + slice_size)] != text[p_slice.0..p_slice.1] {
                        eprintln!("g");
                        return false;
                    }

                    i += slice_size;
                }

                if i != text.len() {
                    eprintln!("h");
                    return false;
                }
            }
        }

        if !missing_indices.is_empty() {
            eprintln!("i");
            return false;
        }

        true
    }
}