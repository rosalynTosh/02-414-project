//! Implementations of [`PatternMatcher`](crate::PatternMatcher).
//! 
//! The following algorithms are implemented as pattern matchers:
//! - Naive matching ([`NaiveMatcher`](naive::NaiveMatcher))
//! - The Z-Algorithm ([`ZAlgorithmMatcher`](z_algorithm::ZAlgorithmMatcher))
//! - Knuth-Morris-Pratt, via two different approaches ([`KmpDfaMatcher`](kmp_via_dfa::KmpDfaMatcher),
//!   [`KmpSpmMatcher`](kmp_via_spm::KmpSpmMatcher))
//! - Shift-And ([`ShiftAndMatcher`](shift_and::ShiftAndMatcher))

pub mod naive;
pub mod z_algorithm;
pub mod kmp_via_dfa;
pub mod kmp_via_spm;
pub mod shift_and;