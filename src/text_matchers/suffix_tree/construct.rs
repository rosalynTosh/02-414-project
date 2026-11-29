use std::{cmp::Ordering::{Equal, Greater, Less}, collections::HashMap, debug_assert, fmt::Debug, hash::Hash};

use crate::{debug_assert_consistent_with, text_matchers::suffix_tree::{partial_suffix_tree::{PSTChild, PSTInner, PartialSuffixTree}, suffix_tree::SuffixTree}};

pub fn construct_suffix_tree<T: Eq + Hash + Copy + Debug>(text: &[T]) -> SuffixTree<T> {
    let mut partial_suffix_tree = PartialSuffixTree::init(text[0]);

    for i in 1..text.len() {
        partial_suffix_tree.push(&text[0..i], &text[0..=i]);
    }

    // Final phase: insert '$'

    unsafe {
        let mut curr_node = partial_suffix_tree.last_phase_node;
        let mut curr_child_offset = partial_suffix_tree.last_phase_child_offset;

        #[cfg(debug_assertions)]
        let mut link_back_to: Option<*mut PSTInner<T>> = None;

        'phase: loop {
            println!("phase$iter {:?}", curr_child_offset);
            match curr_child_offset {
                None => {
                    if !(*curr_node).is_suffix {
                        // Case B

                        (*curr_node).is_suffix = true;

                        debug_assert!(link_back_to.is_none());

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

                        debug_assert!(link_back_to.is_none());

                        break 'phase;
                    }
                }
                Some((child, offset)) => {
                    // Case E

                    debug_assert!(0 < offset && offset < (*child).slice.1.unwrap_or(text.len()) - (*child).slice.0);
                    debug_assert!(std::ptr::eq(&**(*curr_node).children.get(&text[(*child).slice.0]).unwrap(), child));

                    let old_cs1 = (*child).slice.1;
                    (*child).slice.1 = Some((*child).slice.0 + offset);

                    let split_node = Box::new(PSTInner {
                        children: HashMap::new(),
                        is_suffix: true,
                        suffix_link: None,
                    });

                    let old_child_node = std::mem::replace(&mut (*child).subtree, split_node);

                    (*child).subtree.children.insert(text[(*child).slice.0 + offset], Box::new(PSTChild {
                        slice: ((*child).slice.0 + offset, old_cs1),
                        subtree: old_child_node,
                    }));

                    #[cfg(debug_assertions)]
                    if let Some(lbt) = link_back_to {
                        (*lbt).suffix_link = Some(&raw mut *(*child).subtree);
                        link_back_to = None;
                    }

                    match (*curr_node).suffix_link {
                        Some(ptr) => {
                            // Need to walk `offset` characters down from ptr

                            let mut next_node = ptr;
                            let mut j: usize = 0;
                            loop {
                                let wrapped_nc = (*next_node).children.get_mut(&text[(*child).slice.0 + j]);

                                // We can safely unwrap this; why is left as an exercise to the reader (TODO)
                                let next_child = wrapped_nc.unwrap();

                                match next_child.slice.1 {
                                    Some(ncs1) => {
                                        let ncs_size = ncs1 - next_child.slice.0;

                                        match Ord::cmp(&ncs_size, &(offset - j)) {
                                            Less => {
                                                next_node = &raw mut *next_child.subtree;
                                                j += ncs_size;
                                            }
                                            Equal => {
                                                curr_node = &raw mut *next_child.subtree;
                                                curr_child_offset = None;

                                                // Next case is A, B, or C
                                                #[cfg(debug_assertions)]
                                                {
                                                    (*child).subtree.suffix_link = Some(curr_node);
                                                }

                                                continue 'phase;
                                            }
                                            Greater => {
                                                curr_node = next_node;
                                                curr_child_offset = Some((&raw mut **next_child, offset - j));

                                                // Next case is E
                                                #[cfg(debug_assertions)]
                                                {
                                                    link_back_to = Some(&raw mut *(*child).subtree);
                                                }

                                                continue 'phase;
                                            }
                                        }
                                    }
                                    None => {
                                        curr_node = next_node;
                                        curr_child_offset = Some((&raw mut **next_child, offset - j));

                                        // Next case is E
                                        #[cfg(debug_assertions)]
                                        {
                                            link_back_to = Some(&raw mut *(*child).subtree);
                                        }

                                        continue 'phase;
                                    }
                                }
                            }
                        }
                        None => {
                            // This case can only occur if curr_node is the root node
                            debug_assert!(std::ptr::eq(curr_node, &*partial_suffix_tree.inner));

                            // Need to walk `offset - 1` characters down root, skipping first

                            let mut next_node = &raw mut *partial_suffix_tree.inner;
                            let mut j: usize = 1;
                            loop {
                                let wrapped_nc = (*next_node).children.get_mut(&text[(*child).slice.0 + j]);

                                // We can safely unwrap this; why is left as an exercise to the reader (TODO)
                                let next_child = wrapped_nc.unwrap();

                                match (next_child.slice.1, offset - j) {
                                    (_, 0) => {
                                        curr_node = next_node;
                                        curr_child_offset = None;

                                        // Next case is A, B, or C
                                        #[cfg(debug_assertions)]
                                        {
                                            (*child).subtree.suffix_link = Some(curr_node);
                                        }

                                        continue 'phase;
                                    }
                                    (Some(ncs1), _) => {
                                        let ncs_size = ncs1 - next_child.slice.0;

                                        match Ord::cmp(&ncs_size, &(offset - j)) {
                                            Less => {
                                                next_node = &raw mut *next_child.subtree;
                                                j += ncs_size;
                                            }
                                            Equal => {
                                                curr_node = &raw mut *next_child.subtree;
                                                curr_child_offset = None;

                                                // Next case is A, B, or C
                                                #[cfg(debug_assertions)]
                                                {
                                                    (*child).subtree.suffix_link = Some(curr_node);
                                                }

                                                continue 'phase;
                                            }
                                            Greater => {
                                                curr_node = next_node;
                                                curr_child_offset = Some((&raw mut **next_child, offset - j));

                                                // Next case is E
                                                #[cfg(debug_assertions)]
                                                {
                                                    link_back_to = Some(&raw mut *(*child).subtree);
                                                }

                                                continue 'phase;
                                            }
                                        }
                                    }
                                    (None, _) => {
                                        curr_node = next_node;
                                        curr_child_offset = Some((&raw mut **next_child, offset - j));

                                        // Next case is E
                                        #[cfg(debug_assertions)]
                                        {
                                            link_back_to = Some(&raw mut *(*child).subtree);
                                        }

                                        continue 'phase;
                                    }
                                }
                            }
                        }
                    }
                }
            }
            println!("fin phase$iter");
        }

        debug_assert!(link_back_to.is_none());
    }

    dbg!(&partial_suffix_tree);

    debug_assert_consistent_with!(partial_suffix_tree, text);

    partial_suffix_tree.to_suffix_tree(text)
}