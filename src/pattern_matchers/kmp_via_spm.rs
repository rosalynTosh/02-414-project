//! Contains the [`KmpSpmMatcher`] pattern matcher, which is an implementation of Knuth-Morris-Pratt via Z-arrays.
//! 
//! The implementation uses an `spm` (suffix-prefix mismatch) array to represents the distance to backtrack in the case
//! of a mismatch. This implementation is subtly different from the DFA-based one in the
//! [`kmp_via_dfa`](crate::pattern_matchers::kmp_via_dfa) module: it will never need to backtrack multiple times while
//! looking at a single character in the text, which improves its constant-factor in many cases (though the worst-case
//! asymptotic time complexity of both implementations is still `O(n)`).
//! 
//! This module makes use of the [`z_algorithm`] module's [`ZArray`](z_algorithm::ZArray) type to do some of the work
//! required to construct the `spm` array.

use crate::{pattern_matcher::PatternMatcher, pattern_matcher_unit_tests, pattern_matchers::z_algorithm};

/// Implements Knuth-Morris-Pratt as a [`PatternMatcher`] via suffix-prefix mismatch arrays, which are constructed using
/// Z-arrays.
pub struct KmpSpmMatcher<'p, T: Eq> {
    pattern: &'p [T],

    // The spm (suffix-prefix mismatch) array; spm[i] is defined as the length of the longest substring of the pattern
    // that ends at i, and matches a prefix of the pattern, and is not followed by a character that matches the
    // character following the matching prefix of the pattern.
    spm: Vec<usize>,
}

/// An iterator over match indices returned by a [`KmpSpmMatcher`].
/// 
/// The item type is [`usize`], representing the number of characters preceding the match (or equivalently, the index of
/// the first character in the match).
pub struct KmpSpmIndexIterator<'m, 'p, 't, T: Eq> {
    matcher: &'m KmpSpmMatcher<'p, T>,
    text: &'t [T],

    // Current index into the pattern.
    p: usize,
    // Current index into the text.
    c: usize,
}

impl<'m, 'p, 't, T: Eq> Iterator for KmpSpmIndexIterator<'m, 'p, 't, T> {
    type Item = usize;

    fn next(&mut self) -> Option<Self::Item> {
        while self.c + ((self.matcher.pattern.len() - 1) - self.p) < self.text.len() {
            while self.p < self.matcher.pattern.len() && self.matcher.pattern[self.p] == self.text[self.c] {
                self.p += 1;
                self.c += 1;
            }

            if self.p == self.matcher.pattern.len() {
                if self.p == 0 {
                    self.c += 1;
                    return Some((self.c - 1) - self.matcher.pattern.len());
                } else {
                    self.p = self.matcher.spm[self.p];
                    return Some(self.c - self.matcher.pattern.len());
                }
            } else {
                if self.p == 0 {
                    self.c += 1;
                } else {
                    self.p = self.matcher.spm[self.p];
                }
            }
        }

        None
    }
}

impl<'p, T: Eq + 'p> PatternMatcher<'p, T> for KmpSpmMatcher<'p, T> {
    type IndexIterator<'i, 't> = KmpSpmIndexIterator<'i, 'p, 't, T> where Self: 'i, T: 't;

    fn from_pattern(pattern: &'p [T]) -> Option<KmpSpmMatcher<'p, T>> {
        if pattern.len() == 0 {
            return None;
        }

        Some(KmpSpmMatcher {
            pattern,
            spm: {
                let z_array = z_algorithm::ZArray::construct_unchecked(pattern);
                let mut spm: Vec<usize> = vec![0; pattern.len() + 1];

                let mut i = pattern.len() - 1;
                while i >= 1 {
                    spm[i + z_array.index_unchecked(i)] = z_array.index_unchecked(i);
                    i -= 1;
                }

                spm
            },
        })
    }

    fn find_indices_in<'i, 't>(&'i self, text: &'t [T]) -> Self::IndexIterator<'i, 't> {
        KmpSpmIndexIterator {
            matcher: self,
            text,
            p: 0,
            c: 0,
        }
    }
}

pattern_matcher_unit_tests!(KmpSpmMatcher);