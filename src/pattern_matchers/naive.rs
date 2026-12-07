//! Contains the [`NaiveMatcher`] pattern matcher.
//! 
//! This module implements the naive exact matching algorithm according to the [`PatternMatcher`] trait. It operates
//! near-identically to the [`NaiveMatcher`](crate::text_matchers::naive::NaiveMatcher) type in the
//! [`text_matchers::naive`](crate::text_matchers::naive) module.
//! 
//! Although the [`NaiveMatcher`] takes a pattern one time via the [`from_pattern`](NaiveMatcher::from_pattern) method,
//! it does not do any preprocessing of it.

use crate::{pattern_matcher::PatternMatcher, pattern_matcher_unit_tests};

/// Implements the naive exact matching algorithm as a [`PatternMatcher`].
/// 
/// This algorithm has a worst-case time complexity of O(pattern.len() * text.len()), which is suboptimal. It does no
/// preprocessing of the pattern.
pub struct NaiveMatcher<'p, T: Eq> {
    pattern: &'p [T],
}

/// An iterator over match indices returned by a [`NaiveMatcher`].
/// 
/// The item type is [`usize`], representing the number of characters preceding the match (or equivalently, the index of
/// the first character in the match, if the pattern is a non-empty string).
pub struct NaiveIndexIterator<'m, 'p, 't, T: Eq> {
    matcher: &'m NaiveMatcher<'p, T>,
    text: &'t [T],

    // Current index into the text.
    i: usize,
}

impl<'m, 'p, 't, T: Eq> Iterator for NaiveIndexIterator<'m, 'p, 't, T> {
    type Item = usize;

    fn next(&mut self) -> Option<Self::Item> {
        'outer: while self.i + self.matcher.pattern.len() < self.text.len() + 1 {
            for k in 0..self.matcher.pattern.len() {
                if self.text[self.i + k] != self.matcher.pattern[k] {
                    self.i += 1;
                    continue 'outer;
                }
            }

            self.i += 1;
            return Some(self.i - 1);
        }

        None
    }
}

impl<'p, T: Eq> PatternMatcher<'p, T> for NaiveMatcher<'p, T> {
    type IndexIterator<'i, 't> = NaiveIndexIterator<'i, 'p, 't, T> where Self: 'i, T: 't;

    fn from_pattern(pattern: &'p [T]) -> Option<NaiveMatcher<'p, T>> {
        Some(NaiveMatcher {
            pattern,
        })
    }

    fn find_indices_in<'i, 't>(&'i self, text: &'t [T]) -> Self::IndexIterator<'i, 't> {
        NaiveIndexIterator {
            matcher: self,
            text,
            i: 0,
        }
    }
}

pattern_matcher_unit_tests!(NaiveMatcher);