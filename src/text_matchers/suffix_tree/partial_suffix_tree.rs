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
    pub(super) suffix_link: Option<*mut PartialSuffixTree<T>>,
}

#[cfg(debug_assertions)]
impl<T: Eq + Hash + Copy + Debug> PartialSuffixTree<T> {
    pub fn is_consistent_with(&self, text_prefix: &[T]) -> bool {
        use std::{collections::HashSet};

        let mut missing_indices: HashSet<usize> = (0..=text_prefix.len()).collect();
        let mut stack: Vec<(Vec<(usize, usize)>, &PartialSuffixTree<T>)> = vec![(Vec::new(), self)];

        while let Some((p_slices, node)) = stack.pop() {
            let is_root = std::ptr::eq(self, node);
            let is_internal = node.children.len() != 0;

            for (c, child) in &node.children {
                let cs1 = child.slice.1.unwrap_or(text_prefix.len());

                if !(child.slice.0 < cs1 && cs1 <= text_prefix.len()) {
                    eprintln!("b {} {} {}", child.slice.0, cs1, text_prefix.len());
                    return false;
                }

                if *c != text_prefix[child.slice.0] {
                    eprintln!("c");
                    return false;
                }

                if child.subtree.children.len() == 1 && !child.subtree.is_suffix {
                    eprintln!("d");
                    return false;
                }

                stack.push(({
                    let mut sub_p_slices = p_slices.clone();
                    sub_p_slices.push((child.slice.0, cs1));
                    sub_p_slices
                }, &child.subtree));
            }

            if node.is_suffix {
                let inv_suffix_index: usize = p_slices.iter().map(|(ps0, ps1)| ps1 - ps0).sum();

                if inv_suffix_index > text_prefix.len() {
                    eprintln!("j");
                    return false;
                }

                let suffix_index = text_prefix.len() - inv_suffix_index;

                if !missing_indices.remove(&suffix_index) {
                    eprintln!("e");
                    return false;
                }

                let mut i = suffix_index;
                for p_slice in &p_slices {
                    let slice_size = p_slice.1 - p_slice.0;

                    if i + slice_size > text_prefix.len() {
                        eprintln!("f");
                        return false;
                    }

                    if text_prefix[i..(i + slice_size)] != text_prefix[p_slice.0..p_slice.1] {
                        eprintln!("g");
                        return false;
                    }

                    i += slice_size;
                }
            } else if !is_internal {
                eprintln!("l");
                return false;
            }

            match node.suffix_link {
                Some(suffix_link) if is_internal && !is_root => {
                    unsafe {
                        let mut seen: HashSet<*const PartialSuffixTree<T>> = HashSet::new();
                        let mut curr_node = suffix_link;
                        while !std::ptr::eq(curr_node, self) {
                            seen.insert(curr_node as *const _);

                            match (*curr_node).suffix_link {
                                None => {
                                    eprintln!("s");
                                    return false;
                                }
                                Some(node) => {
                                    if seen.contains(&(node as *const _)) {
                                        eprintln!("t {:?} {:?} {:?}", node, seen, suffix_link);
                                        return false;
                                    }

                                    curr_node = node;
                                }
                            }
                        }
                    }

                    if p_slices[0].0 + 1 == p_slices[0].1 && p_slices.len() == 1 {
                        if !std::ptr::eq(suffix_link, self) {
                            eprintln!("m {:?} {:?}", suffix_link, &raw const self);
                            return false;
                        }
                    } else {
                        eprintln!("--");

                        let mut p_slice = p_slices[0];
                        let mut i: usize = 0;
                        let mut p_slice_size = p_slice.1 - p_slice.0;
                        let mut p_slice_offset: usize = 1;

                        if p_slice_size == 1 {
                            i += 1;
                            p_slice = p_slices[i];
                            p_slice_size = p_slice.1 - p_slice.0;
                            p_slice_offset = 0;
                        }

                        let mut linked_pst = self;
                        let mut child = match linked_pst.children.get(&text_prefix[p_slice.0 + p_slice_offset]) {
                            Some(child) => child,
                            None => {
                                eprintln!("n");
                                return false;
                            }
                        };
                        let mut cs1 = child.slice.1.unwrap_or(text_prefix.len());
                        let mut child_slice_size = cs1 - child.slice.0;
                        let mut child_slice_offset: usize = 0;

                        loop {
                            use std::cmp::Ordering::{Equal, Greater, Less};

                            eprintln!("p_slices: {:?}", p_slices);
                            eprintln!("p_slice: {:?}; i: {}; p_slice_size: {}; p_slice_offset: {}", p_slice, i, p_slice_size, p_slice_offset);
                            eprintln!("linked_pst: {:?}; child: {:?}; child_slice_offset: {}", linked_pst as *const _, child, child_slice_offset);

                            match Ord::cmp(&(child_slice_size - child_slice_offset), &(p_slice_size - p_slice_offset)) {
                                Less => {
                                    eprintln!("Less {:?} {:?}", &text_prefix[child.slice.0 + child_slice_offset..cs1], &text_prefix[p_slice.0 + p_slice_offset..p_slice.1]);

                                    p_slice_offset += child_slice_size - child_slice_offset;

                                    linked_pst = &child.subtree;
                                    child = match linked_pst.children.get(&text_prefix[p_slice.0 + p_slice_offset]) {
                                        Some(child) => child,
                                        None => {
                                            eprintln!("o");
                                            return false;
                                        }
                                    };
                                    cs1 = child.slice.1.unwrap_or(text_prefix.len());
                                    child_slice_size = cs1 - child.slice.0;
                                    child_slice_offset = 0;
                                }
                                Equal => {
                                    eprintln!("Equal {:?} {:?}", &text_prefix[child.slice.0 + child_slice_offset..cs1], &text_prefix[p_slice.0 + p_slice_offset..p_slice.1]);

                                    eprintln!("child subtree before: {:?}", &child.subtree as *const _);
                                    eprintln!("l before: {:?}", linked_pst as *const _);
                                    linked_pst = &child.subtree;
                                    eprintln!("child subtree after: {:?}", &child.subtree as *const _);
                                    eprintln!("l after: {:?}", linked_pst as *const _);

                                    i += 1;
                                    if i >= p_slices.len() {
                                        if !std::ptr::eq(linked_pst, suffix_link) {
                                            eprintln!("p {:?} {:?}", linked_pst as *const _, suffix_link);
                                            return false;
                                        }
                                        break;
                                    }
                                    p_slice = p_slices[i];
                                    p_slice_size = p_slice.1 - p_slice.0;
                                    p_slice_offset = 0;

                                    child = match linked_pst.children.get(&text_prefix[p_slice.0]) {
                                        Some(child) => child,
                                        None => {
                                            eprintln!("q");
                                            return false;
                                        }
                                    };
                                    cs1 = child.slice.1.unwrap_or(text_prefix.len());
                                    child_slice_size = cs1 - child.slice.0;
                                    child_slice_offset = 0;
                                }
                                Greater => {
                                    eprintln!("Greater {:?} {:?}", &text_prefix[child.slice.0 + child_slice_offset..cs1], &text_prefix[p_slice.0 + p_slice_offset..p_slice.1]);

                                    child_slice_offset += p_slice_size - p_slice_offset;

                                    i += 1;
                                    if i >= p_slices.len() {
                                        eprintln!("r");
                                        return false;
                                    }
                                    p_slice = p_slices[i];
                                    p_slice_size = p_slice.1 - p_slice.0;
                                    p_slice_offset = 0;
                                }
                            }
                        }
                    }
                }
                None if !is_internal || is_root => {}
                _ => {
                    eprintln!("k");
                    return false;
                }
            }
        }

        if !missing_indices.is_empty() {
            eprintln!("i {:?}", missing_indices);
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
            suffix_link: None,
        };
        let init_root_node_ptr = &raw mut init_root_node;

        unsafe {
            (*init_child_node_ptr).suffix_link = Some(init_root_node_ptr);
        }

        ensures!(init_root_node.is_consistent_with(&[first_char]));

        init_root_node
    }

    fn to_suffix_tree_unchecked(&self, text_len: usize, suffix_offset: usize) -> SuffixTree<T> {
        let mut children = HashMap::new();

        for (ch, child) in &self.children {
            let cs1 = child.slice.1.unwrap_or(text_len);

            children.insert(*ch, STChild {
                slice: (child.slice.0, cs1),
                subtree: child.subtree.to_suffix_tree_unchecked(text_len, suffix_offset + (cs1 - child.slice.0)),
            });
        }

        SuffixTree {
            children,
            suffix_index: self.is_suffix.then_some(text_len - suffix_offset),
        }
    }

    pub fn to_suffix_tree(&self, text: &[T]) -> SuffixTree<T> {
        requires!(self.is_consistent_with(text));

        let suffix_tree = self.to_suffix_tree_unchecked(text.len(), 0);

        eprintln!("\nSuffix tree:");
        dbg!(&suffix_tree);

        ensures!(suffix_tree.is_consistent_with(text));
        
        suffix_tree
    }
}