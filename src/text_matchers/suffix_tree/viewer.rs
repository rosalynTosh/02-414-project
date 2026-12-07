use std::hash::Hash;

use crate::text_matchers::suffix_tree::{STChild, suffix_tree::{STNode, SuffixTree}};

/// An iterator over the children of a node in a suffix tree.
/// 
/// The item type is a nested tuple `(c, (lo, hi))`, where `c` is the first character of the child's edge label and `lo`
/// and `hi` are the lower (inclusive) and upper (exclusive) bounds of the edge label in the text associated with the
/// suffix tree.
pub struct SuffixTreeViewerChildren<'s, T: Eq + Hash + Copy> {
    // The iterator returned by calling HashMap::iter on an STNode.
    entries: std::collections::hash_map::Iter<'s, T, Box<STChild<T>>>,
}

impl<'s, T: Eq + Hash + Copy> Iterator for SuffixTreeViewerChildren<'s, T> {
    /// A nested tuple `(c, (lo, hi))`, where `c` is the first character of the child's edge label and `lo` and `hi` are
    /// the lower (inclusive) and upper (exclusive) bounds of the edge label in the text associated with the suffix
    /// tree.
    type Item = (T, (usize, usize));

    fn next(&mut self) -> Option<Self::Item> {
        self.entries.next().map(|(c, child)| {
            (*c, child.slice)
        })
    }
}

/// A utility for traversing a suffix tree, given an immutable reference to it.
/// 
/// The viewer will point to a "current" node in the suffix tree, and allow movement to parents and children of the
/// current node.
pub struct SuffixTreeViewer<'s, T: Eq + Hash + Copy> {
    // The suffix tree's root node.
    root: &'s STNode<T>,

    // A stack of the ancestors of the current node, in order from the root (`0`) to the current child's parent
    // (`parents.len() - 1`).
    parents: Vec<&'s STNode<T>>,

    // The current node.
    curr: &'s STNode<T>,
}

impl<'s, T: Eq + Hash + Copy> SuffixTreeViewer<'s, T> {
    /// Initializes a SuffixTreeViewer from an immutable reference to a SuffixTree.
    /// 
    /// The viewer will initially have the root node as its current node.
    pub fn from_suffix_tree(suffix_tree: &'s SuffixTree<T>) -> Self {
        Self {
            root: &*suffix_tree.inner,
            parents: Vec::new(),
            curr: &*suffix_tree.inner,
        }
    }

    /// Sets the suffix tree viewer's current node to the suffix tree's root node.
    pub fn goto_root(&mut self) {
        self.parents.clear();
        self.curr = self.root;
    }

    /// Returns whether the suffix tree viewer's current node is the suffix tree's root node.
    pub fn is_root(&self) -> bool {
        return std::ptr::eq(self.curr, self.root);
    }

    /// Tries to set the suffix tree viewer's current node to the current node's parent.
    /// 
    /// If the current node is the suffix tree's root node, returns false and continues to point to the root node.
    /// Otherwise, succeeds and returns true.
    pub fn try_goto_parent(&mut self) -> bool {
        let parent = self.parents.pop();

        match parent {
            Some(p) => {
                self.curr = p;

                true
            }
            None => {
                false
            }
        }
    }

    /// Returns an iterator over the children of the suffix tree viewer's current node.
    /// 
    /// The item type is a nested tuple `(c, (lo, hi))`, where `c` is the first character of the child's edge label and
    /// `lo` and `hi` are the lower (inclusive) and upper (exclusive) bounds of the edge label in the text associated
    /// with the suffix tree.
    pub fn children(&self) -> SuffixTreeViewerChildren<T> {
        SuffixTreeViewerChildren {
            entries: self.curr.children.iter(),
        }
    }

    /// Tries to set the suffix tree viewer's current node to a specified child of the current node.
    /// 
    /// The child is specified by `c`, the first character in the label of the edge pointing to it (this is the first
    /// item in the tuple that's used as the item type of SuffixTreeViewerChildren). Succeeds and returns true if such a
    /// child node exists. Otherwise, retuens false and continues to point to the current node.
    pub fn try_goto_child(&mut self, c: T) -> Option<(usize, usize)> {
        self.curr.children.get(&c).map(|child| {
            self.parents.push(self.curr);
            self.curr = &child.child_node;

            child.slice
        })
    }

    /// Returns the depth of the suffix tree viewer's current node.
    /// 
    /// The root node has depth 0, its children have depth 1, and so on.
    pub fn current_depth(&self) -> usize {
        self.parents.len()
    }
}