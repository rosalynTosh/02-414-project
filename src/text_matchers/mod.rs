//! Implementations of [`TextMatcher`](crate::TextMatcher).
//! 
//! The following algorithms are implemented as text matchers:
//! - Naive matching ([`NaiveMatcher`](naive::NaiveMatcher))
//! - Suffix tree construction (with Ukkonen's algorithm) and traversal
//!   ([`SuffixTreeMatcher`](suffix_tree::SuffixTreeMatcher))

pub mod naive;
pub mod suffix_tree;