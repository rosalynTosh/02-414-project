//! Implements exact-matching for strings (and slices over other types) using many of the algorithms presented in the CMU course 02-414 String Algorithms.
//! 
//! This library includes two types of matcher: [`PatternMatcher`]s, which preprocess a pattern for use on one or more texts, and [`TextMatcher`]s, which preprocess a text for use with one or more patterns.
//! 
//! It implements the following algorithms as pattern matchers:
//! - Naive matching ([`NaiveMatcher`](pattern_matchers::naive::NaiveMatcher))
//! - The Z-Algorithm ([`ZAlgorithmMatcher`](pattern_matchers::z_algorithm::ZAlgorithmMatcher))
//! - Knuth-Morris-Pratt, using two different approaches ([`KmpMemoMatcher`](pattern_matchers::kmp_memo::KmpMemoMatcher), [`KmpSpmMatcher`](pattern_matchers::kmp_spm::KmpSpmMatcher))
//! - Shift-And ([`ShiftAndMatcher`](pattern_matchers::shift_and::ShiftAndMatcher))
//! 
//! It implements the following algorithms as text matchers:
//! - Naive matching ([`NaiveMatcher`](text_matchers::naive::NaiveMatcher))
//! - Suffix tree construction (with Ukkonen's algorithm) and traversal ([`SuffixTreeMatcher`](text_matchers::suffix_tree::SuffixTreeMatcher))
//! 
//! You may implement the [`PatternMatcher<T>`] or [`TextMatcher<T>`] traits yourself, and you may use the [`pattern_matcher_unit_tests`] and [`text_matcher_unit_tests`] macros to insert the same unit tests used by the library's built-in implementations.
//! 
//! Additionally, some useful utilities from the [`z_algorithm`](pattern_matchers::z_algorithm) and [`suffix_tree`](text_matchers::suffix_tree) modules are public:
//! - The [`construct_z_array`](pattern_matchers::z_algorithm::construct_z_array) function
//! - The [`construct_suffix_tree`](text_matchers::suffix_tree::construct_suffix_tree) function and [`SuffixTree`](text_matchers::suffix_tree::SuffixTree) type
//! - The [`SuffixTreeViewer`](text_matchers::suffix_tree::SuffixTreeViewer) type, which provides an interface for traversing suffix trees

mod pattern_matcher;
pub mod pattern_matchers;

pub use pattern_matcher::PatternMatcher;

mod text_matcher;
pub mod text_matchers;

pub use text_matcher::TextMatcher;

mod macros;
mod matcher_unit_tests;