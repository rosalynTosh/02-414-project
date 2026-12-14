#[cfg(debug_assertions)]
use core::panic;
use std::fmt::Debug;
use std::{cmp::Ordering::{Equal, Greater, Less}, collections::HashMap, debug_assert, hash::Hash};

use crate::macros::{ensures_consistent_with, requires, requires_consistent_with};
use crate::text_matchers::suffix_tree::suffix_tree::STNode;
use crate::{text_matchers::suffix_tree::suffix_tree::{SuffixTree, STChild}};

// A child of an inner node in a partial suffix tree.
#[derive(Debug)]
pub(super) struct PSTChild<T: Eq + Hash + Copy> {
    // The start (inclusive) and end (exclusive) indices of the slice of the text which labels the edge connecting this
    // child to its parent. The end index can be None, which represents a leaf node's "pointer" to the current length of
    // the prefix of the text that the partial suffix tree represents.
    pub(super) slice: (usize, Option<usize>),

    // The chuld node.
    pub(super) child_node: Box<PSTNode<T>>,
}

// A node in a partial suffix tree.
#[derive(Debug)]
pub(super) struct PSTNode<T: Eq + Hash + Copy> {
    // The children of this node. The key for a child is the first character in the label of the edge leading to it,
    // which is always unique.
    pub(super) children: HashMap<T, Box<PSTChild<T>>>,

    // Represents whether this node is currently known to correspond to a suffix of the text.
    pub(super) is_suffix: bool,

    // Raw pointer representing the node's suffix link, if any. An Option-wrapped pointer is optimized to a nullable
    // pointer, so this is the same size as any other pointer.
    pub(super) suffix_link: Option<*mut PSTNode<T>>,
}

impl<T: Eq + Hash + Copy> Drop for PSTNode<T> {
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

// A partial suffix tree, represents an intermediate step in Ukkonen's algorithm.
#[derive(Debug)]
pub(super) struct PartialSuffixTree<T: Eq + Hash + Copy> {
    // The root node of the partial suffix tree.
    pub(super) inner: Box<PSTNode<T>>,

    // Raw pointer to the node that the previous phase of Ukkonen's algorithm finished on.
    pub(super) last_phase_node: *mut PSTNode<T>,

    // If this is Some(...), then it contains a raw pointer to a PSTChild that is in last_phase_node.children, and an
    // offset into its label (ranging from 1 (inclusive) to the label's length minus 1 (inclusive)).
    pub(super) last_phase_child_offset: Option<(*mut PSTChild<T>, usize)>,
}

#[cfg(debug_assertions)]
impl<T: Eq + Hash + Copy + Debug> PSTNode<T> {
    // Asserts that a partial suffix tree node is a valid root node for the text_prefix given. Only available when
    // compiling with debug assertions. This is a rather slow function (it's superlinear-time in the number of child
    // nodes), so it should never be used unless debugging the partial suffix tree implementation.
    pub fn assert_consistent_with(&self, text_prefix: &[T]) {
        use std::{collections::HashSet};

        let mut missing_indices: HashSet<usize> = (0..=text_prefix.len()).collect();
        let mut stack: Vec<(Vec<(usize, usize)>, &PSTNode<T>)> = vec![(Vec::new(), self)];

        while let Some((p_slices, node)) = stack.pop() {
            let is_root = std::ptr::eq(self, node);
            let is_internal = node.children.len() != 0;

            for (c, child) in &node.children {
                let cs1 = child.slice.1.unwrap_or(text_prefix.len());

                if !(child.slice.0 < cs1) {
                    panic!("Child {:?} of node {:?}: slice {:?} out of bounds (out of order, as hi bound resolves to {:?})", c, node as *const _, child.slice, cs1);
                }

                if !(cs1 <= text_prefix.len()) {
                    panic!("Child {:?} of node {:?}: slice {:?} out of bounds (max hi bound is {:?} inclusive)", c, node as *const _, child.slice, text_prefix.len());
                }

                if *c != text_prefix[child.slice.0] {
                    panic!("Child {:?} of node {:?}: child key inconsistent with text_prefix[child.slice.0 = {:?}] = {:?}", c, node as *const _, child.slice.0, text_prefix[child.slice.0]);
                }

                if child.child_node.children.len() == 1 && !child.child_node.is_suffix {
                    panic!("Child {:?} of node {:?}: unoptimized, has precisely 1 child node (and is not itself a suffix)", c, node as *const _);
                }

                stack.push(({
                    let mut sub_p_slices = p_slices.clone();
                    sub_p_slices.push((child.slice.0, cs1));
                    sub_p_slices
                }, &child.child_node));
            }

            if node.is_suffix {
                let inv_suffix_index: usize = p_slices.iter().map(|(ps0, ps1)| ps1 - ps0).sum();

                if inv_suffix_index > text_prefix.len() {
                    panic!("Node {:?}: sum of slices is too high ({:?}, max is {:?} inclusive)", node as *const _, inv_suffix_index, text_prefix.len());
                }

                let suffix_index = text_prefix.len() - inv_suffix_index;

                if !missing_indices.remove(&suffix_index) {
                    panic!("Node {:?}: duplicate suffix index {:?}", node as *const _, suffix_index);
                }

                let mut i = suffix_index;
                for p_slice in &p_slices {
                    let slice_size = p_slice.1 - p_slice.0;

                    if i + slice_size > text_prefix.len() {
                        panic!("Node {:?}: incorrect suffix index ({:?}, too low) or parent slices (sum too high)", node as *const _, suffix_index);
                    }

                    if text_prefix[i..(i + slice_size)] != text_prefix[p_slice.0..p_slice.1] {
                        panic!("Node {:?}: inconsistent suffix slices: text_prefix slice {:?}..{:?} is {:?}, but corresponding slice of suffix is {:?}", node as *const _, p_slice.0, p_slice.1, &text_prefix[p_slice.0..p_slice.1], &text_prefix[i..(i + slice_size)]);
                    }

                    i += slice_size;
                }
            } else if !is_internal {
                panic!("Node {:?}: non-internal node not marked as a suffix", node as *const _);
            }

            match node.suffix_link {
                Some(_) if !is_internal => {
                    panic!("Node {:?}: non-internal node with suffix link (points to {:?})", node as *const _, node.suffix_link);
                }
                Some(_) if is_root => {
                    panic!("Node {:?}: root node has suffix link (points to {:?})", node as *const _, node.suffix_link);
                }
                Some(suffix_link) if is_internal && !is_root => {
                    unsafe {
                        let mut seen: HashSet<*const PSTNode<T>> = HashSet::new();
                        let mut curr_node = suffix_link;
                        while !std::ptr::eq(curr_node, self) {
                            seen.insert(curr_node as *const _);

                            match (*curr_node).suffix_link {
                                None => {
                                    panic!("Node {:?}: incomplete suffix link chain, stops at {:?}", node as *const _, curr_node);
                                }
                                Some(node) => {
                                    if seen.contains(&(node as *const _)) {
                                    panic!("Node {:?}: circular suffix link chain, cycles at {:?}", node as *const _, curr_node);
                                    }

                                    curr_node = node;
                                }
                            }
                        }
                    }

                    if p_slices[0].0 + 1 == p_slices[0].1 && p_slices.len() == 1 {
                        if !std::ptr::eq(suffix_link, self) {
                            panic!("Node {:?}: suffix link should go directly to root ({:?}), points to {:?} instead", node as *const _, self as *const _, suffix_link);
                        }
                    } else {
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
                                panic!("Node {:?}: can't trace path to suffix link (first iter.)", node as *const _);
                            }
                        };
                        let mut cs1 = child.slice.1.unwrap_or(text_prefix.len());
                        let mut child_slice_size = cs1 - child.slice.0;
                        let mut child_slice_offset: usize = 0;

                        loop {
                            use std::cmp::Ordering::{Equal, Greater, Less};

                            match Ord::cmp(&(child_slice_size - child_slice_offset), &(p_slice_size - p_slice_offset)) {
                                Less => {
                                    p_slice_offset += child_slice_size - child_slice_offset;

                                    linked_pst = &child.child_node;
                                    child = match linked_pst.children.get(&text_prefix[p_slice.0 + p_slice_offset]) {
                                        Some(child) => child,
                                        None => {
                                            panic!("Node {:?}: can't trace path to suffix link (non-first iter., Less)", node as *const _);
                                        }
                                    };
                                    cs1 = child.slice.1.unwrap_or(text_prefix.len());
                                    child_slice_size = cs1 - child.slice.0;
                                    child_slice_offset = 0;
                                }
                                Equal => {
                                    linked_pst = &child.child_node;

                                    i += 1;
                                    if i >= p_slices.len() {
                                        if !std::ptr::eq(linked_pst, suffix_link) {
                                            panic!("Node {:?}: inconsistent suffix link (traced string to {:?}, but node points to {:?})", node as *const _, linked_pst as *const _, suffix_link);
                                        }
                                        break;
                                    }
                                    p_slice = p_slices[i];
                                    p_slice_size = p_slice.1 - p_slice.0;
                                    p_slice_offset = 0;

                                    child = match linked_pst.children.get(&text_prefix[p_slice.0]) {
                                        Some(child) => child,
                                        None => {
                                            panic!("Node {:?}: can't trace path to suffix link (non-first iter., Equal)", node as *const _);
                                        }
                                    };
                                    cs1 = child.slice.1.unwrap_or(text_prefix.len());
                                    child_slice_size = cs1 - child.slice.0;
                                    child_slice_offset = 0;
                                }
                                Greater => {
                                    child_slice_offset += p_slice_size - p_slice_offset;

                                    i += 1;
                                    if i >= p_slices.len() {
                                        panic!("Node {:?}: inconsistent suffix link (traced string to its bounds in {:?}, but node points to {:?})", node as *const _, linked_pst as *const _, suffix_link);
                                    }
                                    p_slice = p_slices[i];
                                    p_slice_size = p_slice.1 - p_slice.0;
                                    p_slice_offset = 0;
                                }
                            }
                        }
                    }
                }
                None if is_internal && !is_root => {
                    panic!("Node {:?}: internal non-root node with no suffix link", node as *const _);
                }
                _ => {}
            }
        }
    }
}

#[cfg(debug_assertions)]
impl<T: Eq + Hash + Copy + Debug> PartialSuffixTree<T> {
    // Asserts that a partial suffix tree is valid for the text_prefix given. Only available when compiling with debug
    // assertions. This is a rather slow function (it's superlinear-time in the number of child nodes), so it should
    // never be used unless debugging the partial suffix tree implementation.
    pub fn assert_consistent_with(&self, text_prefix: &[T]) {
        self.inner.assert_consistent_with(text_prefix);
    }
}

// Represents a position in a partial suffix tree, obtained by walking down a specified number of characters from a node
// in case E of Ukkonen's algorithm. This uses only raw pointers, so it's unsafe and used only in limited places.
struct PSTPositionPointer<T: Eq + Hash + Copy + Debug> {
    // This node is either the position being pointed to (cases B or C of Ukkonen's algorithm), or the parent node of
    // the edge label the position is part of the way down in (cases D or E of Ukkonen's algorithm).
    node: *mut PSTNode<T>,

    // If this is Some(...), then it contains a raw pointer to a PSTChild that is in node.children, and an offset into
    // its label (ranging from 1 (inclusive) to the label's length minus 1 (inclusive)).
    child_offset: Option<(*mut PSTChild<T>, usize)>,
}

impl<T: Eq + Hash + Copy + Debug> PartialSuffixTree<T> {
    // Initializes a partial suffix tree containing a single character, first_char. PartialSuffixTree has no way to
    // initialize a partial suffix tree corresponding to the empty string, since it's a special case that can easily
    // be avoided by just rejecting empty texts in SuffixTreeMatcher.
    pub fn init(first_char: T) -> Self {
        let mut root_node_children = HashMap::new();
        root_node_children.insert(first_char, Box::new(PSTChild {
            slice: (0, None),
            child_node: Box::new(PSTNode {
                children: HashMap::new(),
                is_suffix: true,
                suffix_link: None,
            }),
        }));
        let mut root_node = Box::new(PSTNode {
            children: root_node_children,
            is_suffix: true,
            suffix_link: None,
        });
        let root_node_ptr = &raw mut *root_node;

        let partial_suffix_tree = Self {
            inner: root_node,
            last_phase_node: root_node_ptr,
            last_phase_child_offset: None,
        };

        ensures_consistent_with!(partial_suffix_tree, &[first_char]);

        partial_suffix_tree
    }

    // Converts a partial suffix tree to a SuffixTree. This should only be called after the PST has had the full text
    // "pushed" to it (one call to PartialSuffixTree::push corresponds to one phase of Ukkonen's algorithm) and after
    // it has been finalized (the call to PartialSuffixTree::finalize corresponds to one phase of Ukkonen's algorithm)
    // which pushes an imaginary end-of-text character.
    pub fn to_suffix_tree(&self, text: &[T]) -> SuffixTree<T> {
        requires_consistent_with!(self, text);

        // Can't just use recursion, because sometimes it causes a stack overflow
        let mut children_stack: Vec<HashMap<T, Box<STChild<T>>>> = vec![HashMap::new()];
        let mut stack: Vec<(&PSTNode<T>, T, (usize, usize), usize, bool)> = Vec::new();

        for (ch, child) in &self.inner.children {
            let cs1 = child.slice.1.unwrap_or(text.len());

            stack.push((&*child.child_node, *ch, (child.slice.0, cs1), cs1 - child.slice.0, false));
        }

        while let Some((node, ch, slice, suffix_offset, from_child)) = stack.pop() {
            if from_child {
                let children = children_stack.pop().unwrap();

                children_stack.last_mut().unwrap().insert(ch, Box::new(STChild {
                    slice: slice,
                    child_node: Box::new(STNode {
                        children,
                        suffix_index: node.is_suffix.then_some(text.len() - suffix_offset),
                    }),
                }));
            } else {
                stack.push((node, ch, slice, suffix_offset, true));

                let children = HashMap::new();

                children_stack.push(children);

                for (ch, child) in &node.children {
                    let cs1 = child.slice.1.unwrap_or(text.len());

                    stack.push((&*child.child_node, *ch, (child.slice.0, cs1), suffix_offset + (cs1 - child.slice.0), false));
                }
            }
        }

        let root_node = Box::new(STNode {
            children: children_stack.pop().unwrap(),
            suffix_index: self.inner.is_suffix.then_some(text.len()),
        });

        debug_assert!(children_stack.pop().is_none());

        let suffix_tree = SuffixTree { inner: root_node };

        #[cfg(debug_assertions)]
        ensures_consistent_with!(suffix_tree, text);
        
        suffix_tree
    }

    // Jumps to the suffix link of `curr_node`, then walks down by `offset` number of characters along the edges that
    // match a prefix of `child_text_slice`, which should be a slice starting at some index in `text_prefix`.
    unsafe fn walk_down(&mut self, child_text_slice: &[T], offset: usize, curr_node: *mut PSTNode<T>) -> PSTPositionPointer<T> {
        requires!(child_text_slice.len() >= offset);

        unsafe {
            match (*curr_node).suffix_link {
                Some(ptr) => {
                    // Need to walk `offset` characters down from ptr

                    let mut next_node = ptr;
                    let mut j: usize = 0;
                    loop {
                        let wrapped_nc = (*next_node).children.get_mut(&child_text_slice[j]);

                        let next_child = wrapped_nc.unwrap();

                        match next_child.slice.1 {
                            Some(ncs1) => {
                                let ncs_size = ncs1 - next_child.slice.0;

                                match Ord::cmp(&ncs_size, &(offset - j)) {
                                    Less => {
                                        next_node = &raw mut *next_child.child_node;
                                        j += ncs_size;
                                    }
                                    Equal => {
                                        // Next case is A, B, or C
                                        return PSTPositionPointer {
                                            node: &raw mut *next_child.child_node,
                                            child_offset: None,
                                        };
                                    }
                                    Greater => {
                                        // Next case is E
                                        return PSTPositionPointer {
                                            node: next_node,
                                            child_offset: Some((&raw mut **next_child, offset - j)),
                                        };
                                    }
                                }
                            }
                            None => {
                                // Next case is E
                                return PSTPositionPointer {
                                    node: next_node,
                                    child_offset: Some((&raw mut **next_child, offset - j)),
                                };
                            }
                        }
                    }
                }
                None => {
                    // This case can only occur if curr_node is the root node
                    debug_assert!(std::ptr::eq(curr_node, &*self.inner));

                    // Need to walk `offset - 1` characters down root, skipping first

                    let mut next_node = &raw mut *self.inner;
                    let mut j: usize = 1;
                    loop {
                        let wrapped_nc = (*next_node).children.get_mut(&child_text_slice[j]);

                        let next_child = wrapped_nc.unwrap();

                        match (next_child.slice.1, (offset - j)) {
                            (_, 0) => {
                                // Next case is A, B, or C
                                return PSTPositionPointer {
                                    node: next_node,
                                    child_offset: None,
                                };
                            }
                            (Some(ncs1), _) => {
                                let ncs_size = ncs1 - next_child.slice.0;

                                match Ord::cmp(&ncs_size, &(offset - j)) {
                                    Less => {
                                        next_node = &raw mut *next_child.child_node;
                                        j += ncs_size;
                                    }
                                    Equal => {
                                        // Next case is A, B, or C
                                        return PSTPositionPointer {
                                            node: &raw mut *next_child.child_node,
                                            child_offset: None,
                                        };
                                    }
                                    Greater => {
                                        // Next case is E
                                        return PSTPositionPointer {
                                            node: next_node,
                                            child_offset: Some((&raw mut **next_child, offset - j)),
                                        };
                                    }
                                }
                            }
                            (None, _) => {
                                // Next case is E
                                return PSTPositionPointer {
                                    node: next_node,
                                    child_offset: Some((&raw mut **next_child, offset - j)),
                                };
                            }
                        }
                    }
                }
            }
        }
    }

    // Appends one character to the partial suffix tree by running one phase of Ukkonen's algorithm. The
    // `text_prefix_with_pushed_char` argument should be the prefix of the text which contains all characters up to and
    // including the character being pushed.
    pub fn push(&mut self, text_prefix_with_pushed_char: &[T]) {
        let i = text_prefix_with_pushed_char.len() - 1;
        let ch = text_prefix_with_pushed_char[i];
        let text = text_prefix_with_pushed_char;

        requires_consistent_with!(self, &text_prefix_with_pushed_char[0..i]);

        unsafe {
            let mut curr_node = self.last_phase_node;
            let mut curr_child_offset = self.last_phase_child_offset;

            let mut link_back_to: Option<*mut PSTNode<T>> = None;

            'phase: loop {
                match curr_child_offset {
                    None => {
                        match (*curr_node).children.get_mut(&ch) {
                            None => {
                                // Case B

                                let child_node = Box::new(PSTNode {
                                    children: HashMap::new(),
                                    is_suffix: true,
                                    suffix_link: None,
                                });

                                (*curr_node).children.insert(ch, Box::new(PSTChild {
                                    slice: (i, None),
                                    child_node,
                                }));

                                debug_assert!(link_back_to.is_none());

                                match (*curr_node).suffix_link {
                                    Some(ptr) => {
                                        curr_node = ptr;
                                        curr_child_offset = None;
                                    }
                                    None => {
                                        self.last_phase_node = curr_node;
                                        self.last_phase_child_offset = None;

                                        break 'phase;
                                    }
                                }
                            }
                            Some(child) => {
                                // Case C

                                debug_assert!(link_back_to.is_none());

                                match child.slice.1 {
                                    Some(cs1) if cs1 - child.slice.0 == 1 => {
                                        self.last_phase_node = &raw mut *child.child_node;
                                        self.last_phase_child_offset = None;
                                    }
                                    _ => {
                                        self.last_phase_node = curr_node;
                                        self.last_phase_child_offset = Some((&raw mut **child, 1));
                                    }
                                }

                                break 'phase;
                            }
                        }
                    }
                    Some((child, offset)) => {
                        debug_assert!(0 < offset && offset < (*child).slice.1.unwrap_or(i) - (*child).slice.0);
                        debug_assert!(std::ptr::eq(&**(*curr_node).children.get(&text[(*child).slice.0]).unwrap(), child));

                        if text[(*child).slice.0 + offset] == ch {
                            // Case D

                            debug_assert!(link_back_to.is_none());

                            match (*child).slice.1 {
                                Some(cs1) if cs1 - (*child).slice.0 == offset + 1 => {
                                    self.last_phase_node = &raw mut *(*child).child_node;
                                    self.last_phase_child_offset = None;
                                }
                                _ => {
                                    self.last_phase_node = curr_node;
                                    self.last_phase_child_offset = Some((child, offset + 1));
                                }
                            }

                            break 'phase;
                        } else {
                            // Case E

                            let old_cs1 = (*child).slice.1;
                            (*child).slice.1 = Some((*child).slice.0 + offset);

                            let this_child_node = Box::new(PSTNode {
                                children: HashMap::new(),
                                is_suffix: true,
                                suffix_link: None,
                            });

                            let mut split_node_children = HashMap::new();
                            split_node_children.insert(ch, Box::new(PSTChild {
                                slice: (i, None),
                                child_node: this_child_node,
                            }));

                            let split_node = Box::new(PSTNode {
                                children: split_node_children,
                                is_suffix: false,
                                suffix_link: None,
                            });

                            let old_child_node = std::mem::replace(&mut (*child).child_node, split_node);

                            (*child).child_node.children.insert(text[(*child).slice.0 + offset], Box::new(PSTChild {
                                slice: ((*child).slice.0 + offset, old_cs1),
                                child_node: old_child_node,
                            }));

                            if let Some(lbt) = link_back_to {
                                (*lbt).suffix_link = Some(&raw mut *(*child).child_node);
                                link_back_to = None;
                            }

                            let walk_down = self.walk_down(&text[(*child).slice.0..], offset, curr_node);

                            curr_node = walk_down.node;
                            curr_child_offset = walk_down.child_offset;

                            match curr_child_offset {
                                None => {
                                    // Next case is A, B, or C
                                    (*child).child_node.suffix_link = Some(curr_node);
                                }
                                Some(_) => {
                                    // Next case is E
                                    link_back_to = Some(&raw mut *(*child).child_node);
                                }
                            }
                        }
                    }
                }
            }

            debug_assert!(link_back_to.is_none());
        }

        ensures_consistent_with!(self, text_prefix_with_pushed_char);
    }

    // Appends an imaginary end-of-text character to the partial suffix tree by running one phase of Ukkonen's
    // algorithm. Unlike `push`, this doesn't create child nodes. Instead, it just marks nodes by setting `is_suffix` to
    // true. This may only be called once on a partial suffix tree, and only after all characters have been `push`ed to
    // it, and it must be called before `to_suffix_tree`. The `text` argument should be the full text which the suffix
    // tree being built will represent.
    pub fn finalize(&mut self, text: &[T]) {
        requires_consistent_with!(self, text);

        unsafe {
            let mut curr_node = self.last_phase_node;
            let mut curr_child_offset = self.last_phase_child_offset;

            #[cfg(debug_assertions)]
            let mut link_back_to: Option<*mut PSTNode<T>> = None;

            'phase: loop {
                match curr_child_offset {
                    None => {
                        if !(*curr_node).is_suffix {
                            // Case B

                            (*curr_node).is_suffix = true;

                            #[cfg(debug_assertions)]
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

                            #[cfg(debug_assertions)]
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

                        let split_node = Box::new(PSTNode {
                            children: HashMap::new(),
                            is_suffix: true,
                            suffix_link: None,
                        });

                        let old_child_node = std::mem::replace(&mut (*child).child_node, split_node);

                        (*child).child_node.children.insert(text[(*child).slice.0 + offset], Box::new(PSTChild {
                            slice: ((*child).slice.0 + offset, old_cs1),
                            child_node: old_child_node,
                        }));

                        #[cfg(debug_assertions)]
                        if let Some(lbt) = link_back_to {
                            (*lbt).suffix_link = Some(&raw mut *(*child).child_node);
                            link_back_to = None;
                        }

                        let walk_down = self.walk_down(&text[(*child).slice.0..], offset, curr_node);

                        curr_node = walk_down.node;
                        curr_child_offset = walk_down.child_offset;

                        #[cfg(debug_assertions)]
                        match curr_child_offset {
                            None => {
                                // Next case is A, B, or C
                                (*child).child_node.suffix_link = Some(curr_node);
                            }
                            Some(_) => {
                                // Next case is E
                                link_back_to = Some(&raw mut *(*child).child_node);
                            }
                        }
                    }
                }
            }

            #[cfg(debug_assertions)]
            debug_assert!(link_back_to.is_none());
        }

        ensures_consistent_with!(self, text);
    }
}