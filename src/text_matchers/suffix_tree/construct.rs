use std::{collections::HashMap, debug_assert, hash::Hash, unimplemented};

use crate::text_matchers::suffix_tree::{partial_suffix_tree::{PSTChild, PartialSuffixTree}, suffix_tree::SuffixTree};

pub fn construct_suffix_tree<T: Eq + Hash + Copy>(text: &[T]) -> SuffixTree<T> {
    let mut partial_suffix_tree = PartialSuffixTree::init(text[0]);
    let mut last_phase_final_node = &raw mut partial_suffix_tree;
    let mut last_phase_final_child_offset: Option<(*mut PSTChild<T>, usize)> = None;

    for (i, ch) in text.iter().enumerate() {
        unsafe {
            let mut suffix_link_chain: Vec<*mut PartialSuffixTree<T>> = Vec::new();

            let mut curr_node = last_phase_final_node;

            'phase: loop {
                match last_phase_final_child_offset {
                    None => {
                        match (*curr_node).children.get_mut(ch) {
                            None => {
                                // Case B

                                let mut child_node = PartialSuffixTree {
                                    children: HashMap::new(),
                                    suffix_index: Some(Some(i)),
                                    suffix_link: None,
                                };
                                let child_node_ptr = &raw mut child_node;

                                (*curr_node).children.insert(*ch, PSTChild {
                                    slice: (i, None),
                                    subtree: child_node,
                                });

                                suffix_link_chain.push(child_node_ptr);

                                match (*curr_node).suffix_link {
                                    Some(ptr) => {
                                        curr_node = ptr;
                                    }
                                    None => {
                                        last_phase_final_node = curr_node;
                                        last_phase_final_child_offset = None;

                                        break 'phase;
                                    }
                                }
                            }
                            Some(child) => {
                                // Case C

                                match child.slice.1 {
                                    Some(cs1) if cs1 - child.slice.0 == 1 => {
                                        last_phase_final_node = &raw mut child.subtree;
                                        last_phase_final_child_offset = None;
                                    }
                                    _ => {
                                        last_phase_final_child_offset = Some((child, 1));
                                    }
                                }

                                break 'phase;
                            }
                        }
                    }
                    Some((child, offset)) => {
                        if &text[(*child).slice.0 + offset] == ch {
                            // Case D

                            match (*child).slice.1 {
                                Some(cs1) if cs1 - (*child).slice.0 == offset + 1 => {
                                    last_phase_final_node = &raw mut (*child).subtree;
                                    last_phase_final_child_offset = None;
                                }
                                _ => {
                                    last_phase_final_child_offset = Some((child, offset + 1));
                                }
                            }

                            break 'phase;
                        } else {
                            // Case E

                            unimplemented!();
                        }
                    }
                }
            }

            let mut prev_node_ptr = last_phase_final_node; // TODO
            for next_node_ptr in suffix_link_chain {
                (*next_node_ptr).suffix_link = Some(prev_node_ptr);
                prev_node_ptr = next_node_ptr;
            }
        }

        debug_assert!(partial_suffix_tree.is_consistent_with(&text[0..i]));
    }

    partial_suffix_tree.into_suffix_tree(text)
}