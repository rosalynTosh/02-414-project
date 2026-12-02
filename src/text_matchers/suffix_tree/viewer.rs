use std::hash::Hash;

use crate::text_matchers::suffix_tree::{STChild, suffix_tree::SuffixTree};

pub struct SuffixTreeViewerChildren<'s, T: Eq + Hash + Copy> {
    entries: std::collections::hash_map::Iter<'s, T, STChild<T>>,
}

impl<'s, T: Eq + Hash + Copy> Iterator for SuffixTreeViewerChildren<'s, T> {
    type Item = (T, (usize, usize));

    fn next(&mut self) -> Option<Self::Item> {
        self.entries.next().map(|(c, child)| {
            (*c, child.slice)
        })
    }
}

pub struct SuffixTreeViewer<'s, T: Eq + Hash + Copy> {
    root: &'s SuffixTree<T>,
    parents: Vec<&'s SuffixTree<T>>,
    curr: &'s SuffixTree<T>,
}

impl<'s, T: Eq + Hash + Copy> SuffixTreeViewer<'s, T> {
    pub fn from_suffix_tree(suffix_tree: &'s SuffixTree<T>) -> Self {
        Self {
            root: suffix_tree,
            parents: Vec::new(),
            curr: suffix_tree,
        }
    }

    pub fn goto_root(&mut self) {
        self.parents.clear();
        self.curr = self.root;
    }

    pub fn is_root(&self) -> bool {
        return std::ptr::eq(self.curr, self.root);
    }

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

    pub fn children(&self) -> SuffixTreeViewerChildren<T> {
        SuffixTreeViewerChildren {
            entries: self.curr.children.iter(),
        }
    }

    pub fn try_goto_child(&mut self, c: T) -> Option<(usize, usize)> {
        self.curr.children.get(&c).map(|child| {
            self.parents.push(self.curr);
            self.curr = &child.subtree;

            child.slice
        })
    }

    pub fn depth(&self) -> usize {
        self.parents.len()
    }
}