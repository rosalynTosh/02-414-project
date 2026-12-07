//! Suffix trees and the [`SuffixTreeMatcher`] text matcher.
//! 
//! This module contains an implementation of suffix trees, using Ukkonen's algorithm for suffix tree construction. It
//! uses them to provide a [`TextMatcher`](crate::TextMatcher) implementation that preprocesses the text into a suffix
//! tree. Once the preprocessing is finished, exact matches of arbitrary patterns can quickly be found and iterated
//! over by taking advantage of the properties of the suffix tree data structure.
//! 
//! To make use of the [`SuffixTree`] implementation in your own code without revealing internal implementation details
//! of the data structure, the [`SuffixTreeViewer`] type is provided, which provides functionality for traversing a
//! [`SuffixTree`].

mod suffix_tree;
mod partial_suffix_tree;
mod matcher;
mod viewer;

pub(crate) use suffix_tree::STChild;
pub use suffix_tree::SuffixTree;
pub use matcher::{SuffixTreeMatcher, SuffixTreeIndexIterator};
pub use viewer::{SuffixTreeViewer, SuffixTreeViewerChildren};