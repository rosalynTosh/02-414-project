//! Contains the [`NaiveMatcher`] text matcher.
//! 
//! This module implements the naive exact matching algorithm according to the [`TextMatcher`] trait. It operates
//! near-identically to the [`NaiveMatcher`](crate::pattern_matchers::naive::NaiveMatcher) type in the
//! [`pattern_matchers::naive`](crate::pattern_matchers::naive) module.
//! 
//! Although the [`NaiveMatcher`] takes a text one time via the [`from_text`](NaiveMatcher::from_text) method, it does
//! not do any preprocessing of it.

use crate::{text_matcher::TextMatcher, text_matcher_unit_tests};

/// Implements the naive exact matching algorithm as a [`TextMatcher`].
/// 
/// This algorithm has a worst-case time complexity of O(pattern.len() * text.len()), which is suboptimal. It does no
/// preprocessing of the text.
pub struct NaiveMatcher<'t, T: Eq> {
    text: &'t [T],
}

/// An iterator over match indices returned by a [`NaiveMatcher`].
/// 
/// The item type is [`usize`], representing the number of characters preceding the match (or equivalently, the index of
/// the first character in the match, if the pattern is a non-empty string).
pub struct NaiveIndexIterator<'m, 'p, 't, T: Eq> {
    matcher: &'m NaiveMatcher<'t, T>,
    pattern: &'p [T],
    i: usize,
}

impl<'m, 'p, 't, T: Eq> Iterator for NaiveIndexIterator<'m, 'p, 't, T> {
    type Item = usize;

    fn next(&mut self) -> Option<Self::Item> {
        'outer: while self.i + self.pattern.len() < self.matcher.text.len() + 1 {
            for k in 0..self.pattern.len() {
                if self.matcher.text[self.i + k] != self.pattern[k] {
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

impl<'t, T: Eq> TextMatcher<'t, T> for NaiveMatcher<'t, T> {
    type IndexIterator<'i, 'p> = NaiveIndexIterator<'i, 'p, 't, T> where Self: 'i, T: 'p;

    fn from_text(text: &'t [T]) -> Option<NaiveMatcher<'t, T>> {
        Some(NaiveMatcher {
            text,
        })
    }

    fn find_indices_of<'i, 'p>(&'i self, pattern: &'p [T]) -> Self::IndexIterator<'i, 'p> {
        NaiveIndexIterator {
            matcher: self,
            pattern,
            i: 0,
        }
    }
}

text_matcher_unit_tests!(NaiveMatcher);