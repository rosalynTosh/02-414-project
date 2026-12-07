use crate::{macros::requires, pattern_matcher::PatternMatcher, pattern_matcher_unit_tests};

#[derive(Debug)]
pub struct ZArray {
    z_array: Vec<usize>,
}

impl ZArray {
    pub fn construct_unchecked<T: Eq>(string: &[T]) -> Self {
        let size = string.len();

        requires!(size > 0);

        let mut z_array: Vec<usize> = Vec::with_capacity(size - 1);

        if size == 1 {
            return Self { z_array };
        }

        let mut mismatch: Option<usize> = None;
        for k in 0..(size - 1) {
            if string[k] != string[k + 1] {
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
                        if string[k] != string[k + i] {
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
                    if string[k] != string[k + i] {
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
    /// The Z-array of a slice `string` is an array of nonnegative integers with certain properties that make it useful for quickly finding matches. Specifically, if the `i`th element in the Z-array is `z`, then `z` is the largest integer such that `string[0..z] == string[i..i + z]` holds.
    /// 
    /// This function takes `string` in the form of a slice over a type `T`. If you want to pass a [`String`]/[`str`] to the function, you can take several approaches:
    /// 1. You could call [`str::chars`] on the string, collect the [`char`]s into a [`Vec`], and pass it as a slice of chars
    /// 2. You could call [`str::as_bytes`] and pass the slice of [`u8`]s
    /// 
    /// The [`str::as_bytes`] approach is fastest, since it's just returning a reference to the same slice of memory used by the [`str`]. However, the Z-array will count in bytes of UTF-8 rather than characters or graphemes, which may not be intuitive in some cases. The [`str::chars`] approach requires allocating a new collection of [`char`]s, so it takes an additional amount of time and space linear to the length of `string`.
    pub fn construct<T: Eq>(string: &[T]) -> Option<Self> {
        let size = string.len();

        if size == 0 {
            return None;
        }

        Some(Self::construct_unchecked(string))
    }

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

/// An iterator over match indices returned by a [`ZAlgorithmMatcher`]. The item type is [`usize`], representing the
/// number of characters preceding the match (or equivalently, the index of the first character in the match).
pub struct ZAlgorithmIndexIterator<'m, 'p, 't, T: Eq> {
    matcher: &'m ZAlgorithmMatcher<'p, T>,
    text: &'t [T],
    i: usize,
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