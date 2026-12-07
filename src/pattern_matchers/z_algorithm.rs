//! Z-arrays and the [`ZAlgorithmMatcher`] pattern matcher.
//! 
//! This module contains an implementation of Z-arrays, with the [`ZArray`] type, and the Z-algorithm, with the
//! [`ZAlgorithmMatcher`] implementation of [`PatternMatcher`]. It preprocesses the pattern by constructing a
//! [`ZArray`], resulting an `O(n)`-time implementation of exact matching for any given text of length `n`.
//! 
//! You may use [`ZArray`] in your own code using its [`construct`](ZArray::construct) and [`index`](ZArray::index)
//! methods (and their unchecked counterparts), and the
//! [`KmpSpmMatcher`](crate::pattern_matchers::kmp_via_spm::KmpSpmMatcher) pattern matcher in this crate is an example
//! of some code that does so.

use crate::{macros::requires, pattern_matcher::PatternMatcher, pattern_matcher_unit_tests};

/// Represents the Z-array corresponding to a slice.
/// 
/// The Z-array of a slice is an array of nonnegative integers with certain properties that make it useful for quickly
/// finding exact matches. Specifically, if the `i`th element in the Z-array is `z`, then `z` is the largest integer
/// such that `slice[0..z] == slice[i..i + z]` holds.
#[derive(Debug)]
pub struct ZArray {
    // The Z-array, offset by 1 (so `z_array[0]` corresponds to index 1 of the slice).
    z_array: Vec<usize>,
}

impl ZArray {
    /// Constructs a Z-array from a slice.
    /// 
    /// The slice must have a length greater than 0. Use [`ZArray::construct`] if you can't guarantee this condition is
    /// met.
    pub fn construct_unchecked<T: Eq>(slice: &[T]) -> Self {
        let size = slice.len();

        requires!(size > 0);

        let mut z_array: Vec<usize> = Vec::with_capacity(size - 1);

        if size == 1 {
            return Self { z_array };
        }

        let mut mismatch: Option<usize> = None;
        for k in 0..(size - 1) {
            if slice[k] != slice[k + 1] {
                mismatch = Some(k);
                break;
            }
        }

        z_array.push(mismatch.unwrap_or(size - 1));

        if size == 2 {
            return Self { z_array };
        }

        let mut lo: usize = 1;
        let mut hi: usize = 1 + z_array[0];
        'outer: for i in 2..size {
            if i < hi {
                let offset_z = z_array[i - lo - 1];

                if i + offset_z < hi {
                    z_array.push(offset_z);
                } else {
                    for k in (hi - i)..(size - i) {
                        if slice[k] != slice[k + i] {
                            z_array.push(k);
                            lo = i;
                            hi = i + k;
                            continue 'outer;
                        }
                    }

                    z_array.push(size - i);
                    lo = i;
                    hi = size;
                }
            } else {
                for k in 0..(size - i) {
                    if slice[k] != slice[k + i] {
                        z_array.push(k);
                        lo = i;
                        hi = i + k;
                        continue 'outer;
                    }
                }

                z_array.push(size - i);
                lo = i;
                hi = size;
            }
        }
        
        Self { z_array }
    }

    /// Constructs a Z-array from a slice.
    /// 
    /// Returns `None` if (and only if) the slice has length 0. You may use [`ZArray::construct_unchecked`] if you can
    /// guarantee the slice has a length greater than 0.
    pub fn construct<T: Eq>(slice: &[T]) -> Option<Self> {
        let size = slice.len();

        if size == 0 {
            return None;
        }

        Some(Self::construct_unchecked(slice))
    }

    /// Looks up the index `i` in the Z-array.
    /// 
    /// Returns the largest integer `z` such that `slice[0..z] == slice[i..i + z]` holds for the `slice` the Z-array was
    /// constructed from. Return the length of slice if `i` is 0, returns 0 if `i` is the length of the slice, and
    /// returns `None` if `i` is greater than the length of `slice`. You may use [`ZArray::index_unchecked`] if you can
    /// guarantee `i` is greater than 0 and less than the length of the slice.
    pub fn index(&self, i: usize) -> Option<usize> {
        if i == 0 {
            Some(self.z_array.len() + 1)
        } else if i < self.z_array.len() + 1 {
            Some(self.z_array[i - 1])
        } else if i == self.z_array.len() + 1 {
            Some(0)
        } else {
            None
        }
    }

    /// Looks up the index `i` in the Z-array.
    /// 
    /// Returns the largest integer `z` such that `slice[0..z] == slice[i..i + z]` holds for the `slice` the Z-array was
    /// constructed from. The index `i` must be greater than 0 and less than the length of the slice. Use
    /// [`ZArray::index`] if you can't guarantee this condition is met.
    pub fn index_unchecked(&self, i: usize) -> usize {
        requires!(0 < i && i < self.z_array.len() + 1);

        self.z_array[i - 1]
    }
}

/// Implements the Z-algorithm as a [`PatternMatcher`].
pub struct ZAlgorithmMatcher<'p, T: Eq> {
    pattern: &'p [T],
    z_array: ZArray,
}

/// An iterator over match indices returned by a [`ZAlgorithmMatcher`].
/// 
/// The item type is [`usize`], representing the number of characters preceding the match (or equivalently, the index of
/// the first character in the match).
pub struct ZAlgorithmIndexIterator<'m, 'p, 't, T: Eq> {
    matcher: &'m ZAlgorithmMatcher<'p, T>,
    text: &'t [T],

    // The current index into the text.
    i: usize,
    // The lo (inclusive) and hi (exclusive) indices of the Z-box (longest possible substring at a given starting point
    // in the pattern that matches a prefix of the pattern) with the hi bound that's furthest-right that has been
    // found so far. If the index `i` is inside the Z-box, the Z-array gives useful information about whether `i` is the
    // start of a prefix of the pattern.
    lo: usize,
    hi: usize,
}

impl<'m, 'p, 't, T: Eq> Iterator for ZAlgorithmIndexIterator<'m, 'p, 't, T> {
    type Item = usize;

    fn next(&mut self) -> Option<Self::Item> {
        'outer: while self.i < self.text.len() {
            if self.i < self.hi {
                let offset_z = self.matcher.z_array.index_unchecked(self.i - self.lo);

                if self.i + offset_z >= self.hi {
                    let mut k: usize = self.hi - self.i;
                    while k < self.matcher.pattern.len() && k < self.text.len() - self.i {
                        if self.matcher.pattern[k] != self.text[k + self.i] {
                            self.lo = self.i;
                            self.hi = self.i + k;
                            self.i += 1;
                            continue 'outer;
                        }

                        k += 1;
                    }

                    self.lo = self.i;
                    self.hi = self.i + k;
                    self.i += 1;
                    if k == self.matcher.pattern.len() {
                        return Some(self.lo);
                    }
                }
            } else {
                let mut k: usize = 0;
                while k < self.matcher.pattern.len() && k < self.text.len() - self.i {
                    if self.matcher.pattern[k] != self.text[k + self.i] {
                        self.lo = self.i;
                        self.hi = self.i + k;
                        self.i += 1;
                        continue 'outer;
                    }

                    k += 1;
                }

                self.lo = self.i;
                self.hi = self.i + k;
                self.i += 1;
                if k == self.matcher.pattern.len() {
                    return Some(self.lo);
                }
            }

            self.i += 1;
        }

        None
    }
}

impl<'p, T: Eq> PatternMatcher<'p, T> for ZAlgorithmMatcher<'p, T> {
    type IndexIterator<'i, 't> = ZAlgorithmIndexIterator<'i, 'p, 't, T> where Self: 'i, T: 't;

    fn from_pattern(pattern: &'p [T]) -> Option<ZAlgorithmMatcher<'p, T>> {
        if pattern.len() == 0 {
            return None;
        }

        Some(ZAlgorithmMatcher {
            pattern,
            z_array: ZArray::construct_unchecked(pattern),
        })
    }

    fn find_indices_in<'i, 't>(&'i self, text: &'t [T]) -> Self::IndexIterator<'i, 't> {
        ZAlgorithmIndexIterator {
            matcher: self,
            text,
            i: 0,
            lo: 0,
            hi: 0,
        }
    }
}

pattern_matcher_unit_tests!(ZAlgorithmMatcher);