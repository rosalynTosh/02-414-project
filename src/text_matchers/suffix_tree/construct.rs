use std::{cmp::Ordering::{Equal, Greater, Less}, collections::HashMap, debug_assert, eprintln, fmt::Debug, hash::Hash, unimplemented};

use crate::text_matchers::suffix_tree::{partial_suffix_tree::{PSTChild, PartialSuffixTree}, suffix_tree::SuffixTree};

pub fn construct_suffix_tree<T: Eq + Hash + Copy + Debug>(text: &[T]) -> SuffixTree<T> {
    let mut partial_suffix_tree = PartialSuffixTree::init(text[0]);
    let mut last_phase_final_node = &raw mut partial_suffix_tree;
    let mut last_phase_final_child_offset: Option<(*mut PSTChild<T>, usize)> = None;

    dbg!(&partial_suffix_tree);

    for (i, ch) in text.iter().enumerate().skip(1) {
        eprintln!("Phase {} ({:?}):", i, ch);

        unsafe {
            let mut suffix_link_chain: Vec<*mut PartialSuffixTree<T>> = Vec::new();

            let mut curr_node = last_phase_final_node;
            let mut curr_child_offset = last_phase_final_child_offset;

            'phase: loop {
                match curr_child_offset {
                    None => {
                        match (*curr_node).children.get_mut(ch) {
                            None => {
                                // Case B

                                eprintln!("Case B");

                                let mut child_node = PartialSuffixTree {
                                    children: HashMap::new(),
                                    is_suffix: true,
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
                                        curr_child_offset = None;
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

                                eprintln!("Case C");

                                match child.slice.1 {
                                    Some(cs1) if cs1 - child.slice.0 == 1 => {
                                        last_phase_final_node = &raw mut child.subtree;
                                        last_phase_final_child_offset = None;
                                    }
                                    _ => {
                                        last_phase_final_node = curr_node;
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

                            eprintln!("Case D");

                            match (*child).slice.1 {
                                Some(cs1) if cs1 - (*child).slice.0 == offset + 1 => {
                                    last_phase_final_node = &raw mut (*child).subtree;
                                    last_phase_final_child_offset = None;
                                }
                                _ => {
                                    last_phase_final_node = curr_node;
                                    last_phase_final_child_offset = Some((child, offset + 1));
                                }
                            }

                            break 'phase;
                        } else {
                            // Case E

                            eprintln!("Case E");

                            let old_cs1 = (*child).slice.1;
                            (*child).slice.1 = Some((*child).slice.0 + offset);

                            let this_child_node = PartialSuffixTree {
                                children: HashMap::new(),
                                is_suffix: true,
                                suffix_link: None,
                            };

                            let mut split_node_children = HashMap::new();
                            split_node_children.insert(*ch, PSTChild {
                                slice: (i, None),
                                subtree: this_child_node,
                            });

                            let split_node = PartialSuffixTree {
                                children: split_node_children,
                                is_suffix: false,
                                suffix_link: None,
                            };

                            let old_child_node = std::mem::replace(&mut (*child).subtree, split_node);

                            (*child).subtree.children.insert(text[(*child).slice.0 + offset], PSTChild {
                                slice: ((*child).slice.0 + offset, old_cs1),
                                subtree: old_child_node,
                            });

                            suffix_link_chain.push(&raw mut (*child).subtree);

                            match (*curr_node).suffix_link {
                                Some(ptr) => {
                                    // Need to walk `offset` characters down from ptr

                                    let mut next_node = ptr;
                                    let mut j: usize = 0;
                                    while j < offset {
                                        let wrapped_nc = (*next_node).children.get_mut(&text[(*child).slice.0 + j]);

                                        // We can safely unwrap this; why is left as an exercise to the reader (TODO)
                                        let next_child = wrapped_nc.unwrap();

                                        match next_child.slice.1 {
                                            Some(ncs1) => {
                                                let ncs_size = ncs1 - next_child.slice.0;

                                                match Ord::cmp(&ncs_size, &(offset - j)) {
                                                    Less => {
                                                        next_node = &raw mut next_child.subtree;
                                                        j += ncs_size;
                                                    }
                                                    Equal => {
                                                        curr_node = &raw mut next_child.subtree;
                                                        curr_child_offset = None;
                                                        continue 'phase;
                                                    }
                                                    Greater => {
                                                        curr_node = &raw mut next_child.subtree;
                                                        curr_child_offset = Some((&raw mut *next_child, offset - j));
                                                        continue 'phase;
                                                    }
                                                }
                                            }
                                            None => {
                                                unimplemented!();
                                            }
                                        }
                                    }
                                }
                                None => {
                                    // This case can only occur if curr_node is the root node
                                    debug_assert!(std::ptr::eq(curr_node, &partial_suffix_tree));

                                    break 'phase; // TODO: not sure if this is the right thing to do
                                }
                            }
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

        dbg!(&partial_suffix_tree);

        debug_assert!(partial_suffix_tree.is_consistent_with(&text[0..=i]));
    }

    // Final phase: insert '$'

    eprintln!("Phase $:");

    unsafe {
        #[cfg(debug_assertions)]
        let mut suffix_link_chain: Vec<*mut PartialSuffixTree<T>> = Vec::new();

        let mut curr_node = last_phase_final_node;
        let mut curr_child_offset = last_phase_final_child_offset;

        'phase: loop {
            match curr_child_offset {
                None => {
                    if !(*curr_node).is_suffix {
                        // Case B

                        eprintln!("Case B");

                        (*curr_node).is_suffix = true;

                        match (*curr_node).suffix_link {
                            Some(ptr) => {
                                curr_node = ptr;
                                curr_child_offset = None;
                            }
                            None => {
                                break 'phase;
                            }
                        }
                    } else {
                        // Case C

                        eprintln!("Case C");

                        break 'phase;
                    }
                }
                Some((child, offset)) => {
                    // Case E

                    eprintln!("Case E");

                    let old_cs1 = (*child).slice.1;
                    (*child).slice.1 = Some((*child).slice.0 + offset);

                    let split_node = PartialSuffixTree {
                        children: HashMap::new(),
                        is_suffix: true,
                        suffix_link: None,
                    };

                    let old_child_node = std::mem::replace(&mut (*child).subtree, split_node);

                    (*child).subtree.children.insert(text[(*child).slice.0 + offset], PSTChild {
                        slice: ((*child).slice.0 + offset, old_cs1),
                        subtree: old_child_node,
                    });

                    #[cfg(debug_assertions)]
                    suffix_link_chain.push(&raw mut (*child).subtree);

                    match (*curr_node).suffix_link {
                        Some(ptr) => {
                            // Need to walk `offset` characters down from ptr

                            let mut next_node = ptr;
                            let mut j: usize = 0;
                            while j < offset {
                                let wrapped_nc = (*next_node).children.get_mut(&text[(*child).slice.0 + j]);

                                // We can safely unwrap this; why is left as an exercise to the reader (TODO)
                                let next_child = wrapped_nc.unwrap();

                                match next_child.slice.1 {
                                    Some(ncs1) => {
                                        let ncs_size = ncs1 - next_child.slice.0;

                                        match Ord::cmp(&ncs_size, &(offset - j)) {
                                            Less => {
                                                next_node = &raw mut next_child.subtree;
                                                j += ncs_size;
                                            }
                                            Equal => {
                                                curr_node = &raw mut next_child.subtree;
                                                curr_child_offset = None;
                                                continue 'phase;
                                            }
                                            Greater => {
                                                curr_node = &raw mut next_child.subtree;
                                                curr_child_offset = Some((&raw mut *next_child, offset - j));
                                                continue 'phase;
                                            }
                                        }
                                    }
                                    None => {
                                        unimplemented!();
                                    }
                                }
                            }
                        }
                        None => {
                            // This case can only occur if curr_node is the root node
                            debug_assert!(std::ptr::eq(curr_node, &partial_suffix_tree));

                            // unimplemented!();

                            break 'phase; // TODO: not sure if this is correct
                        }
                    }
                }
            }
        }
        
        #[cfg(debug_assertions)]
        {
            let mut prev_node_ptr = last_phase_final_node; // TODO
            for next_node_ptr in suffix_link_chain {
                (*next_node_ptr).suffix_link = Some(prev_node_ptr);
                prev_node_ptr = next_node_ptr;
            }
        }
    }

    dbg!(&partial_suffix_tree);

    partial_suffix_tree.into_suffix_tree(text)
}