//! Implements exact-matching for strings (and slices over other types) using many of the algorithms presented in the CMU course 02-414 String Algorithms.
//! 
//! This library includes two types of matcher: [`PatternMatcher`]s, which preprocess a pattern for use on one or more texts, and [`TextMatcher`]s, which preprocess a text for use with one or more patterns.
//! 
//! It implements the following algorithms as pattern matchers:
//! - Naive matching ([`NaiveMatcher`](pattern_matchers::naive::NaiveMatcher))
//! - The Z-Algorithm ([`ZAlgorithmMatcher`](pattern_matchers::z_algorithm::ZAlgorithmMatcher))
//! - Knuth-Morris-Pratt, via two different approaches ([`KmpDfaMatcher`](pattern_matchers::kmp_via_dfa::KmpDfaMatcher), [`KmpSpmMatcher`](pattern_matchers::kmp_via_spm::KmpSpmMatcher))
//! - Shift-And ([`ShiftAndMatcher`](pattern_matchers::shift_and::ShiftAndMatcher))
//! 
//! It implements the following algorithms as text matchers:
//! - Naive matching ([`NaiveMatcher`](text_matchers::naive::NaiveMatcher))
//! - Suffix tree construction (with Ukkonen's algorithm) and traversal ([`SuffixTreeMatcher`](text_matchers::suffix_tree::SuffixTreeMatcher))
//! 
//! You may implement the [`PatternMatcher<T>`] or [`TextMatcher<T>`] traits yourself, and you may use the [`pattern_matcher_unit_tests`] and [`text_matcher_unit_tests`] macros to insert the same unit tests used by the library's built-in implementations.
//! 
//! Additionally, some useful utilities from the [`z_algorithm`](pattern_matchers::z_algorithm) and [`suffix_tree`](text_matchers::suffix_tree) modules are public:
//! - The [`ZArray`](pattern_matchers::z_algorithm::ZArray) type
//! - The [`SuffixTree`](text_matchers::suffix_tree::SuffixTree) type
//! - The [`SuffixTreeViewer`](text_matchers::suffix_tree::SuffixTreeViewer) type, which provides an interface for traversing suffix trees
//! 
//! TODO: fix the following:
//! This function takes `string` in the form of a slice over a type `T`. If you want to pass a [`String`]/[`str`] to the function, you can take several approaches:
//! 1. You could call [`str::chars`] on the string, collect the [`char`]s into a [`Vec`], and pass it as a slice of chars
//! 2. You could call [`str::as_bytes`] and pass the slice of [`u8`]s
//! 
//! The [`str::as_bytes`] approach is fastest, since it's just returning a reference to the same slice of memory used by the [`str`]. However, the Z-array will count in bytes of UTF-8 rather than characters or graphemes, which may not be intuitive in some cases. The [`str::chars`] approach requires allocating a new collection of [`char`]s, so it takes an additional amount of time and space linear to the length of `string`.

mod pattern_matcher;
pub mod pattern_matchers;

pub use pattern_matcher::PatternMatcher;

mod text_matcher;
pub mod text_matchers;

pub use text_matcher::TextMatcher;

mod macros;
mod matcher_unit_tests;