//! Implementations of [`PatternMatcher`](crate::PatternMatcher).

pub mod naive;
pub mod z_algorithm;
pub mod kmp_via_dfa;
pub mod kmp_via_spm;
pub mod shift_and;