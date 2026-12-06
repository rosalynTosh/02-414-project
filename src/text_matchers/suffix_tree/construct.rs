use std::{fmt::Debug, hash::Hash};

use crate::{macros::debug_assert_consistent_with, text_matchers::suffix_tree::{partial_suffix_tree::PartialSuffixTree, suffix_tree::SuffixTree}};

pub fn construct_suffix_tree<T: Eq + Hash + Copy + Debug>(text: &[T]) -> SuffixTree<T> {
    let mut partial_suffix_tree = PartialSuffixTree::init(text[0]);

    for i in 1..text.len() {
        partial_suffix_tree.push(&text[0..i], &text[0..=i]);
    }

    partial_suffix_tree.finalize(text);

    debug_assert_consistent_with!(partial_suffix_tree, text);

    partial_suffix_tree.to_suffix_tree(text)
}