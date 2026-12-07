//! Implements exact-matching for strings (and slices over other types) using many of the algorithms presented in the
//! CMU course 02-414 String Algorithms.
//! 
//! The exact matching problem takes a text and a pattern and returns all indices in the text where the pattern appears.
//! 
//! This library includes two types of matcher: [`PatternMatcher`]s, which preprocess a pattern for use on one or more
//! texts, and [`TextMatcher`]s, which preprocess a text for use with one or more patterns.
//! 
//! This library implements the following algorithms as pattern matchers:
//! - Naive matching ([`NaiveMatcher`](pattern_matchers::naive::NaiveMatcher))
//! - The Z-Algorithm ([`ZAlgorithmMatcher`](pattern_matchers::z_algorithm::ZAlgorithmMatcher))
//! - Knuth-Morris-Pratt, via two different approaches ([`KmpDfaMatcher`](pattern_matchers::kmp_via_dfa::KmpDfaMatcher),
//!   [`KmpSpmMatcher`](pattern_matchers::kmp_via_spm::KmpSpmMatcher))
//! - Shift-And ([`ShiftAndMatcher`](pattern_matchers::shift_and::ShiftAndMatcher))
//! 
//! This library implements the following algorithms as text matchers:
//! - Naive matching ([`NaiveMatcher`](text_matchers::naive::NaiveMatcher))
//! - Suffix tree construction (with Ukkonen's algorithm) and traversal
//!   ([`SuffixTreeMatcher`](text_matchers::suffix_tree::SuffixTreeMatcher))
//! 
//! You may implement the [`PatternMatcher<T>`] or [`TextMatcher<T>`] traits yourself, and you may use the
//! [`pattern_matcher_unit_tests`] and [`text_matcher_unit_tests`] macros to insert the same unit tests used by the
//! library's built-in implementations.
//! 
//! Additionally, some useful utilities from the [`z_algorithm`](pattern_matchers::z_algorithm) and
//! [`suffix_tree`](text_matchers::suffix_tree) modules are public:
//! - The [`ZArray`](pattern_matchers::z_algorithm::ZArray) type
//! - The [`SuffixTree`](text_matchers::suffix_tree::SuffixTree) type
//! - The [`SuffixTreeViewer`](text_matchers::suffix_tree::SuffixTreeViewer) type, which provides an interface for
//!   traversing suffix trees
//! 
//! ## Working with `&[T]`
//! 
//! The traits and functions in this library work with texts and patterns in the form of slices over generic types `T`.
//! Most implementations will require `T` to implement the [`Eq`], [`Hash`](std::hash::Hash), and/or [`Copy`], traits.
//! The [`PatternMatcher`] and [`TextMatcher`] traits take immutable slices of `T` (`&[T]`) instead of owned
//! collections.
//! 
//! If you want to pass a [`String`]/[`str`] in the form of a(n) `&[T]`, you can take several approaches:
//! 1. You could call [`str::chars`] on the string, collect the [`char`]s into a [`Vec`], and pass it as a slice of
//!    `char`s
//! 2. You could call [`str::as_bytes`] and pass the slice of [`u8`]s
//! 
//! The [`str::as_bytes`] approach is fastest, since it's just returning a reference to the same slice of memory used by
//! the [`str`]. It's also guaranteed to be correct due to the properties of UTF-8. However, the indices (or contents of
//! a [`ZArray`](pattern_matchers::z_algorithm::ZArray)) will count in bytes of UTF-8 rather than characters or
//! graphemes, which may not be intuitive. The [`str::chars`] approach requires allocating a new collection of
//! [`char`]s, so it takes an additional amount of time and space linear to the length of `string`. The test cases in
//! this library use the [`str::chars`] approach.
//! 
//! ## Performance
//! 
//! None of these implementations are thoroughly optimized. However, I did still measure the performance of the seven
//! implemented exact matching algorithms (six, if you ignore the duplicate `NaiveMatcher`s) against one another.
//! 
//! I used three types of `text` and `pattern`:
//! - Strings of only `0x00` bytes (the pathological case for the naive algorithm)
//! - Strings of `0x00` mostly bytes, with 1 in 16 bytes being `0x01`
//! - Strings of `0x00` and `0x01` with equal weighting
//! 
//! There's a general tradeoff between the time it takes to initialize the matcher vs. its constant factors as inputs
//! grow longer.
//! 
//! The trend in initialization time is:
//! - Both `NaiveMatcher`s initialize instantly (~3.5 nanoseconds on my machine, regardless of pattern/text size), since
//!   they do no preprocessing.
//! - The [`ShiftAndMatcher`](pattern_matchers::shift_and::ShiftAndMatcher) pattern matcher initializes more-or-less
//!   instantly as well (~25 nanoseconds on my machine), and initialization time doesn't increase significantly with
//!   larger pattern sizes (I haven't checked, but I would guess it's `O(sigma * log(pattern.len()))`, where `sigma` is
//!   the size of the subset of the alphabet used in the pattern).
//! - The [`ZAlgorithmMatcher`](pattern_matchers::z_algorithm::ZAlgorithmMatcher) and
//!   [`KmpDfaMatcher`](pattern_matchers::kmp_via_dfa::KmpDfaMatcher) pattern matchers take longer to initialize as
//!   the pattern grows larger (by ~3-8 nanoseconds per character on my machine), but the relationship is extremely
//!   weak. Between the two, the fastest depends on the specific contents of the pattern.
//! - The [`KmpSpmMatcher`](pattern_matchers::kmp_via_spm::KmpSpmMatcher) pattern matcher does strictly more work than
//!   the `ZAlgorithmMatcher`, since it constructs a Z-array then uses it to construct an `spm` array, so it's
//!   marginally slower (the time to initialize grows by ~5-8 nanoseconds per character on my machine).
//! - The [`SuffixTreeMatcher`](text_matchers::suffix_tree::SuffixTreeMatcher) is extremely slow to initialize in
//!   comparison with any of the pattern matchers. It's linear or ever-so-slightly superlinear in time relative to the
//!   length of the text, with a constant factor somewhere between 700 and 2600 nanoseconds per character on my machine,
//!   depending on the properties of the text. My implementation of Ukkonen's algorithm is definitely slower than one
//!   would want to use in anything practical.
//! 
//! The trend in the amount of time it takes to match a text/pattern once the matcher is initialized is:
//! - The [`KmpSpmMatcher`](pattern_matchers::kmp_via_spm::KmpSpmMatcher) pattern matcher seems to always be fastest at
//!   matching text with a precomputed pattern. It's relatively linear in time relative to the length of the text, with
//!   a constant factor of somewhere between 1 and 4 nanoseconds per character on my machine.
//! - The [`ZAlgorithmMatcher`](pattern_matchers::z_algorithm::ZAlgorithmMatcher) and
//!   [`KmpDfaMatcher`](pattern_matchers::kmp_via_dfa::KmpDfaMatcher) pattern matchers remain competitive relative to
//!   one another. Their constant factors tend to vary less between one another than either one does across different
//!   types of text (e.g., many repeated `0`s vs. balanced `0`s and `1`s`).
//! - The [`ShiftAndMatcher`](pattern_matchers::shift_and::ShiftAndMatcher) is consistently slower than the Z-algorithm
//!   and KMP pattern matchers, taking about 10 nanoseconds per character on my machine regardless of the shape of the
//!   text.
//! - The [`SuffixTreeMatcher`](text_matchers::suffix_tree::SuffixTreeMatcher) can quickly match patterns against its
//!   preprocessed text. It takes a small amount of work to descend the suffix tree to find the subtree starting with
//!   the given pattern, then it takes an amount of time that grows linearly with the number of match indices for the
//!   iterator to traverse that subtree. On my machine, it takes something like 20-60 nanoseconds per returned index to
//!   match a pattern.
//! - The `NaiveMatcher`s are competitive with the pattern matchers in the best case. On text with random `0`s and `1`s,
//!   they eventually become the fastest as the text size increases, and text with even more randomness would further
//!   advantage it. However, it's the only algorithm in this bunch with a worst-case time complexity of
//!   `O(text.len() * pattern.len())`, and with the pathological case of texts that frequently match a long prefix of
//!   the pattern, the naive algorithm becomes impractically slow even with texts and patterns in the low-thousands of
//!   characters.
//! 
//! If you're doing exact matching on a single `text` and `pattern` pair, or matching the same pattern in multiple
//! texts, you'll most likely get the best reliable performance out of
//! [`KmpSpmMatcher`](pattern_matchers::kmp_via_spm::KmpSpmMatcher). The other non-naive pattern matchers may outperform
//! it in certain niche cases, but it's unlikely to be by a significant factor. If you're matching many patterns against
//! a single text, you'll want to use [`SuffixTreeMatcher`](text_matchers::suffix_tree::SuffixTreeMatcher).
//! 
//! You can find graphs comparing the performance of the implementations (on texts and patterns with mostly `0`s and some
//! infrequent `1`s) in the `benchmark_graphs/` directory.

mod pattern_matcher;
pub mod pattern_matchers;

pub use pattern_matcher::PatternMatcher;

mod text_matcher;
pub mod text_matchers;

pub use text_matcher::TextMatcher;

mod macros;
mod matcher_unit_tests;