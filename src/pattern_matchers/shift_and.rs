//! Contains the [`ShiftAndMatcher`] pattern matcher using 64-bit bitstrings.
//! 
//! The shift-and algorithm takes advantage of the properties of bitwise operations to update numerous fields in a
//! bitstring with a single constant-time operation, with the limitation that the patterns can only be so large (64
//! characters, in this case).
//! 
//! Due to my choice to use a generic type `T` as the characters in the slices that [`PatternMatcher`]s operate on, the
//! bitstrings corresponding to characters in the pattern need to be stored in a [`HashMap`], which negates a lot of the
//! simplicity of the algorithm. It would likely perform much better with a small alphabet that could be used as indices
//! into a fixed-size array or tuple.

use std::{collections::HashMap, hash::Hash};

use crate::{pattern_matcher::PatternMatcher, pattern_matcher_unit_tests};

/// Implements the Shift-And algorithm as a [`PatternMatcher`], using 64-bit strings.
/// 
/// Will reject patterns over 64 characters in length.
pub struct ShiftAndMatcher<'p, T: Eq + Hash + Copy> {
    pattern: &'p [T],

    // For any character `c` in the pattern, maps `c` to a 64-bit unsigned integer with the property that the bit at the
    // `k`th power of 2 is set to 1 if and only if the `k`th character of the pattern is `c`.
    pattern_bitstrings: HashMap<T, u64>,
}

/// An iterator over match indices returned by a [`ShiftAndMatcher`].
/// 
/// The item type is [`usize`], representing the number of characters preceding the match (or equivalently, the index of
/// the first character in the match).
pub struct ShiftAndIndexIterator<'m, 'p, 't, T: Eq + Hash + Copy> {
    matcher: &'m ShiftAndMatcher<'p, T>,
    text: &'t [T],

    // Current index into the text.
    i: usize,
    // Bitstring with the property that the bit representing the `k`th power of 2 is set to 1 if and only if the slice
    // of the pattern from `0` to `k` matches a suffix of the slice of the text from `0` to `i`.
    curr_bitstring: u64,
}

impl<'m, 'p, 't, T: Eq + Hash + Copy> Iterator for ShiftAndIndexIterator<'m, 'p, 't, T> {
    type Item = usize;

    fn next(&mut self) -> Option<Self::Item> {
        while self.i < self.text.len() {
            self.curr_bitstring = (self.curr_bitstring << 1u64) | 1u64;
            self.curr_bitstring &= match self.matcher.pattern_bitstrings.get(&self.text[self.i]) {
                Some(bs) => *bs,
                None => 0u64,
            };

            if (self.curr_bitstring & (1u64 << ((self.matcher.pattern.len() - 1) as u64))) != 0u64 {
                self.i += 1;
                return Some(self.i - self.matcher.pattern.len());
            }

            self.i += 1;
        }

        None
    }
}

impl<'p, T: Eq + Hash + Copy> PatternMatcher<'p, T> for ShiftAndMatcher<'p, T> {
    type IndexIterator<'i, 't> = ShiftAndIndexIterator<'i, 'p, 't, T> where Self: 'i, T: 't;

    fn from_pattern(pattern: &'p [T]) -> Option<ShiftAndMatcher<'p, T>> {
        if pattern.len() == 0 || pattern.len() > 64 {
            return None;
        }
        
        Some(ShiftAndMatcher {
            pattern,
            pattern_bitstrings: {
                let mut pattern_bitstrings: HashMap<T, u64> = HashMap::new();

                for i in 0..pattern.len() {
                    pattern_bitstrings.insert(pattern[i], match pattern_bitstrings.get(&pattern[i]) {
                        Some(bs) => bs | (1u64 << (i as u64)),
                        None => 1u64 << (i as u64),
                    });
                }

                pattern_bitstrings
            },
        })
    }

    fn find_indices_in<'i, 't>(&'i self, text: &'t [T]) -> Self::IndexIterator<'i, 't> {
        ShiftAndIndexIterator {
            matcher: self,
            text,
            i: 0,
            curr_bitstring: 0,
        }
    }
}

pattern_matcher_unit_tests!(ShiftAndMatcher);