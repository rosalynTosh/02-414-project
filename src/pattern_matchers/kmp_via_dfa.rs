//! Contains the [`KmpDfaMatcher`] pattern matcher, which is an implementation of Knuth-Morris-Pratt via DFAs
//! (Deterministic Finite Automata).
//! 
//! The implementation stores the DFA in the form of a `memo` array representing the distance to backtrack in the case
//! of a mismatch.
//! 
//! This crate also contains one other implementation of KMP, which makes use of Z-arrays, within the
//! [`kmp_via_spm`](crate::pattern_matchers::kmp_via_spm) module.

use crate::{pattern_matcher::PatternMatcher, pattern_matcher_unit_tests};

/// Implements Knuth-Morris-Pratt as a [`PatternMatcher`] via DFAs.
pub struct KmpDfaMatcher<'p, T: Eq> {
    pattern: &'p [T],

    // The memo array; memo[k] is defined as the length of the longest proper suffix of the pattern that is also a
    // prefix of the pattern.
    memo: Vec<usize>,
}

/// An iterator over match indices returned by a [`KmpDfaMatcher`].
/// 
/// The item type is [`usize`], representing the number of characters preceding the match (or equivalently, the index of
/// the first character in the match).
pub struct KmpDfaIndexIterator<'m, 'p, 't, T: Eq> {
    matcher: &'m KmpDfaMatcher<'p, T>,
    text: &'t [T],

    // Current index into the pattern.
    p: usize,
    // Current index into the text.
    c: usize,
}

impl<'m, 'p, 't, T: Eq> Iterator for KmpDfaIndexIterator<'m, 'p, 't, T> {
    type Item = usize;

    fn next(&mut self) -> Option<Self::Item> {
        while self.c < self.text.len() {
            while self.p > 0 && self.text[self.c] != self.matcher.pattern[self.p] {
                self.p = self.matcher.memo[self.p];
            }

            if self.text[self.c] == self.matcher.pattern[self.p] {
                self.p += 1;
            }

            if self.p == self.matcher.pattern.len() {
                self.p = self.matcher.memo[self.p];
                self.c += 1;
                return Some(self.c - self.matcher.pattern.len());
            }

            self.c += 1;
        }

        None
    }
}

impl<'p, T: Eq + 'p> PatternMatcher<'p, T> for KmpDfaMatcher<'p, T> {
    type IndexIterator<'i, 't> = KmpDfaIndexIterator<'i, 'p, 't, T> where Self: 'i, T: 't;

    fn from_pattern(pattern: &'p [T]) -> Option<KmpDfaMatcher<'p, T>> {
        if pattern.len() == 0 {
            return None;
        }

        Some(KmpDfaMatcher {
            pattern,
            memo: {
                let mut memo: Vec<usize> = Vec::with_capacity(pattern.len() + 1);

                memo.push(0);
                memo.push(0);

                let mut j: usize = 0;
                for i in 1..pattern.len() {
                    while j > 0 && pattern[i] != pattern[j] {
                        j = memo[j];
                    }

                    if pattern[i] == pattern[j] {
                        j += 1;
                    }

                    memo.push(j);
                }

                memo
            },
        })
    }

    fn find_indices_in<'i, 't>(&'i self, text: &'t [T]) -> Self::IndexIterator<'i, 't> {
        KmpDfaIndexIterator {
            matcher: self,
            text,
            p: 0,
            c: 0,
        }
    }
}

pattern_matcher_unit_tests!(KmpDfaMatcher);