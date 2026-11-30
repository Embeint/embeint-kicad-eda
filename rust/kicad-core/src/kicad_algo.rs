// SPDX-License-Identifier: GPL-3.0-or-later
//! `libs/core/include/core/kicad_algo.h`: the `alg` namespace templates, as the pinned oracle
//! (GCC 13.3, libstdc++, C++20) instantiates them.
//!
//! The templates take iterators and function objects; here a sequence is a slice (KiCad calls
//! them on `std::vector` ranges) and a function object a closure. A closure that can fail returns
//! an error, which stops the algorithm there as an exception thrown by `__f` would.
//!
//! * `run_on_pair`, `adjacent_pairs` and `for_all_pairs` call the closure in the reference's order
//!   with mutable access to the elements (the reference passes `*it` lvalues).
//! * `contains` is `std::find( ... ) != end()`: element `==` value, first match wins.
//! * `pair_contains` converts the value with `static_cast<_Type>` before each comparison, the
//!   second only when the first comparison fails ([`StaticCast`]).
//! * `within_wrapped_range` has the `wxCHECK_MSG( __wrap > 0, false, ... )` assertion and the six
//!   reduction loops in source order. For integers each loop is evaluated in closed form (the
//!   result of repeated exact subtraction or addition); for `double` the loops run step by step,
//!   since each step rounds. A `double` loop that makes no progress never ends in the reference:
//!   it is refused as undefined. One that would run more than [`WRAP_LOOP_LIMIT`] steps is
//!   refused by the port ([`UiHeaderError::IterationLimit`]).
//! * `remove_duplicates` is `erase( std::unique( ... ), end() )` with libstdc++'s `__unique`
//!   (`__adjacent_find`, then the compaction), so a predicate sees the reference's argument pairs.
//! * `signbit` is `v < 0` for integral types.
//! * `longest_common_subset` is the reference's dynamic programme (the longest common contiguous
//!   run), its comparisons in the same order; only two rows of the table are kept, which leaves
//!   every value it reads unchanged.
//! * `lexicographical_compare_three_way` takes the `__cpp_lib_three_way_comparison` branch, which
//!   GCC 13 defines in C++20 (`<algorithm>` includes `<compare>`): libstdc++'s
//!   `std::lexicographical_compare_three_way` with `<=>`, then `equal` -> 0, `less` -> -1 and
//!   anything else (`greater`, or `unordered` for a NaN) -> 1.

use core::cmp::Ordering;

use crate::ui_header::{OnAssert, UiHeaderError, UiResult, WxAssert, WRAP_LOOP_LIMIT};

/// `wxCHECK_MSG( __wrap > 0, false, wxT( "Wrap must be positive!" ) )` in
/// `within_wrapped_range`.
pub const WRAP_ASSERT: WxAssert = WxAssert {
    header: "kicad_algo.h",
    line: 127,
    function: "within_wrapped_range",
    // wxCHECK_MSG passes #cond on through wxFAIL_COND_MSG, which stringifies it again.
    condition: "\"__wrap > 0\"",
    message: "Wrap must be positive!",
};

/// `alg::run_on_pair( __pair, __f )`: `__f( __pair.first )`, then `__f( __pair.second )`.
pub fn run_on_pair<T, E>(
    pair: &mut (T, T),
    mut f: impl FnMut(&mut T) -> Result<(), E>,
) -> Result<(), E> {
    f(&mut pair.0)?;
    f(&mut pair.1)
}

/// `alg::adjacent_pairs( first, last, __f )`: `__f( *follow, *first )` for each sequential pair.
pub fn adjacent_pairs<T, E>(
    values: &mut [T],
    mut f: impl FnMut(&mut T, &mut T) -> Result<(), E>,
) -> Result<(), E> {
    // if( __first != __last ) { __follow = __first; ++__first; for( ; __first != __last; ... ) }
    for first in 1..values.len() {
        let (head, tail) = values.split_at_mut(first);
        if let (Some(follow), Some(current)) = (head.last_mut(), tail.first_mut()) {
            f(follow, current)?;
        }
    }
    Ok(())
}

/// `alg::for_all_pairs( first, last, __f )`: `__f( *follow, *it )` for every pair, `follow`
/// before `it`, in the reference's nested order.
pub fn for_all_pairs<T, E>(
    values: &mut [T],
    mut f: impl FnMut(&mut T, &mut T) -> Result<(), E>,
) -> Result<(), E> {
    for first in 1..values.len() {
        let follow = first - 1;
        for it in first..values.len() {
            let (head, tail) = values.split_at_mut(it);
            if let (Some(a), Some(b)) = (head.get_mut(follow), tail.first_mut()) {
                f(a, b)?;
            }
        }
    }
    Ok(())
}

/// `alg::contains( __container, __value )`: whether some element `== __value`.
pub fn contains<'a, T: PartialEq<V> + 'a, V>(
    container: impl IntoIterator<Item = &'a T>,
    value: V,
) -> bool {
    container.into_iter().any(|element| *element == value)
}

/// `static_cast<T>( value )` for the conversions `pair_contains` instantiations use. Integral
/// narrowing is modular (C++20); a floating value whose truncation does not fit is undefined.
pub trait StaticCast<T>: Copy {
    /// The converted value, or [`UiHeaderError::Undefined`].
    fn static_cast(self) -> UiResult<T>;
}

macro_rules! modular_cast {
    ($($from:ty => $to:ty),* $(,)?) => {$(
        impl StaticCast<$to> for $from {
            #[allow(clippy::cast_possible_truncation, clippy::cast_possible_wrap,
                    clippy::cast_sign_loss, clippy::cast_lossless)]
            fn static_cast(self) -> UiResult<$to> {
                Ok(self as $to)
            }
        }
    )*};
}

modular_cast!(i32 => i32, i64 => i64, i64 => i32, u32 => i32, i32 => i64, u64 => i64, i32 => f64);

macro_rules! float_to_int_cast {
    ($($to:ty),*) => {$(
        impl StaticCast<$to> for f64 {
            #[allow(clippy::cast_possible_truncation)]
            fn static_cast(self) -> UiResult<$to> {
                // Defined iff the truncated value is representable, in [-2^(N-1), 2^(N-1)).
                let limit = -(<$to>::MIN as f64);
                let truncated = self.trunc();
                if !(truncated >= -limit && truncated < limit) {
                    Err(UiHeaderError::Undefined {
                        upstream: "static_cast<integral>( double )",
                        reason: "the truncated value is not representable",
                    })
                } else {
                    Ok(self as $to)
                }
            }
        }
    )*};
}

float_to_int_cast!(i32, i64);

/// `alg::pair_contains( __pair, __value )`: `first == static_cast<_Type>( __value ) ||
/// second == static_cast<_Type>( __value )`.
pub fn pair_contains<T: PartialEq, V: StaticCast<T>>(pair: &(T, T), value: V) -> UiResult<bool> {
    if pair.0 == value.static_cast()? {
        return Ok(true);
    }
    Ok(pair.1 == value.static_cast()?)
}

/// A type `within_wrapped_range` is instantiated with: its six loops.
pub trait WrapValue: Copy + PartialOrd {
    /// `T( 0 )`.
    const ZERO: Self;
    /// `while( x >= wrap ) x -= wrap;`
    fn subtract_while_at_least(x: Self, wrap: Self) -> UiResult<Self>;
    /// `while( x < 0 ) x += wrap;`
    fn add_while_negative(x: Self, wrap: Self) -> UiResult<Self>;
}

macro_rules! integral_wrap {
    ($($t:ty),*) => {$(
        impl WrapValue for $t {
            const ZERO: Self = 0;

            // With wrap > 0 (checked first) repeated exact subtraction from x >= wrap stops at
            // x % wrap; neither form overflows.
            fn subtract_while_at_least(x: Self, wrap: Self) -> UiResult<Self> {
                Ok(if x >= wrap { x % wrap } else { x })
            }

            // Repeated addition to x < 0 stops at the first value in [0, wrap): x % wrap is in
            // (-wrap, 0], so the result is that remainder plus wrap, or 0.
            fn add_while_negative(x: Self, wrap: Self) -> UiResult<Self> {
                if x >= 0 {
                    return Ok(x);
                }
                let r = x % wrap;
                Ok(if r == 0 { 0 } else { r + wrap })
            }
        }
    )*};
}

integral_wrap!(i32, i64);

const NON_TERMINATING: UiHeaderError = UiHeaderError::Undefined {
    upstream: "alg::within_wrapped_range",
    reason: "a wrap loop makes no progress and never terminates",
};

const LOOP_LIMIT: UiHeaderError = UiHeaderError::IterationLimit {
    upstream: "alg::within_wrapped_range",
    limit: WRAP_LOOP_LIMIT,
};

impl WrapValue for f64 {
    const ZERO: Self = 0.0;

    fn subtract_while_at_least(mut x: Self, wrap: Self) -> UiResult<Self> {
        let mut steps = 0u64;
        while x >= wrap {
            let next = x - wrap;
            // The loop state is x alone: an unchanged x repeats forever.
            if next == x {
                return Err(NON_TERMINATING);
            }
            steps += 1;
            if steps > WRAP_LOOP_LIMIT {
                return Err(LOOP_LIMIT);
            }
            x = next;
        }
        Ok(x)
    }

    fn add_while_negative(mut x: Self, wrap: Self) -> UiResult<Self> {
        let mut steps = 0u64;
        while x < 0.0 {
            let next = x + wrap;
            if next == x {
                return Err(NON_TERMINATING);
            }
            steps += 1;
            if steps > WRAP_LOOP_LIMIT {
                return Err(LOOP_LIMIT);
            }
            x = next;
        }
        Ok(x)
    }
}

/// `alg::within_wrapped_range( __val, __minval, __maxval, __wrap )`.
pub fn within_wrapped_range<T: WrapValue>(
    val: T,
    minval: T,
    maxval: T,
    wrap: T,
    on_assert: &mut OnAssert<'_>,
) -> UiResult<bool> {
    // `__wrap > 0` is false for a NaN.
    if wrap.partial_cmp(&T::ZERO) != Some(Ordering::Greater) {
        on_assert(&WRAP_ASSERT)?;
        return Ok(false);
    }
    let maxval = T::subtract_while_at_least(maxval, wrap)?;
    let maxval = T::add_while_negative(maxval, wrap)?;
    let minval = T::subtract_while_at_least(minval, wrap)?;
    let minval = T::add_while_negative(minval, wrap)?;
    let val = T::add_while_negative(val, wrap)?;
    let val = T::subtract_while_at_least(val, wrap)?;
    if maxval > minval {
        Ok(val >= minval && val <= maxval)
    } else {
        Ok(val >= minval || val <= maxval)
    }
}

/// libstdc++'s `std::__unique( first, last, pred )`: the new logical end. Elements past it are
/// what the compaction left there (the reference leaves moved-from values; here the displaced
/// elements), which the caller erases.
fn unique_by<T>(values: &mut [T], mut pred: impl FnMut(&T, &T) -> bool) -> usize {
    let n = values.len();
    // __adjacent_find( first, last, pred ).
    if n == 0 {
        return 0;
    }
    let mut first = 0;
    let mut next = 0;
    let found = loop {
        next += 1;
        if next == n {
            break None;
        }
        if let (Some(a), Some(b)) = (values.get(first), values.get(next)) {
            if pred(a, b) {
                break Some(first);
            }
        }
        first = next;
    };
    let Some(mut dest) = found else {
        return n;
    };
    // __dest = __first; ++__first; while( ++__first != __last ) if( !pred( *__dest, *__first ) )
    // *++__dest = std::move( *__first );
    let mut first = dest + 1;
    loop {
        first += 1;
        if first >= n {
            break;
        }
        let keep = match (values.get(dest), values.get(first)) {
            (Some(a), Some(b)) => !pred(a, b),
            _ => false,
        };
        if keep {
            dest += 1;
            values.swap(dest, first);
        }
    }
    dest + 1
}

/// `alg::remove_duplicates( __c )`: `__c.erase( std::unique( begin, end ), end )`.
pub fn remove_duplicates<T: PartialEq>(container: &mut Vec<T>) {
    let end = unique_by(container, |a, b| a == b);
    container.truncate(end);
}

/// `alg::remove_duplicates( __c, __f )`: `__c.erase( std::unique( begin, end, __f ), end )`.
/// The predicate must be an equivalence relation (the reference's precondition).
pub fn remove_duplicates_by<T>(container: &mut Vec<T>, pred: impl FnMut(&T, &T) -> bool) {
    let end = unique_by(container, pred);
    container.truncate(end);
}

/// The integral types `alg::signbit` accepts.
pub trait Integral: Copy + PartialOrd {
    /// `T( 0 )`.
    const ZERO: Self;
}

macro_rules! integral {
    ($($t:ty),*) => {$( impl Integral for $t { const ZERO: Self = 0; } )*};
}

integral!(i8, i16, i32, i64, u8, u16, u32, u64, isize, usize);

/// `alg::signbit( v )` for integral `v`: `v < 0`.
pub fn signbit<T: Integral>(v: T) -> bool {
    v < T::ZERO
}

/// `alg::longest_common_subset( __c1, __c2 )`: the length of the longest run of consecutive
/// elements common to both containers (the reference's `size_t`).
///
/// # Errors
/// [`UiHeaderError::Alloc`] if the two table rows cannot be allocated.
pub fn longest_common_subset<T: PartialEq>(c1: &[T], c2: &[T]) -> UiResult<u64> {
    const UPSTREAM: UiHeaderError = UiHeaderError::Alloc {
        upstream: "alg::longest_common_subset",
    };
    if c1.is_empty() || c2.is_empty() {
        return Ok(0);
    }
    let width = c2.len().checked_add(1).ok_or(UPSTREAM)?;
    let mut previous: Vec<u64> = Vec::new();
    let mut current: Vec<u64> = Vec::new();
    previous.try_reserve_exact(width).map_err(|_| UPSTREAM)?;
    current.try_reserve_exact(width).map_err(|_| UPSTREAM)?;
    previous.resize(width, 0);
    current.resize(width, 0);
    let mut longest = 0u64;
    for a in c1 {
        // Row i starts as the table's zero-initialised row.
        current.fill(0);
        for (j, b) in c2.iter().enumerate() {
            if a == b {
                // table[i][j] = table[i - 1][j - 1] + 1 (at most min( size1, size2 )).
                let cell = previous.get(j).copied().unwrap_or(0) + 1;
                if let Some(slot) = current.get_mut(j + 1) {
                    *slot = cell;
                }
                longest = longest.max(cell);
            }
        }
        core::mem::swap(&mut previous, &mut current);
    }
    Ok(longest)
}

/// `alg::lexicographical_compare_three_way( first1, last1, first2, last2 )` with `compare` as
/// `*it1 <=> *it2` (`None` for `unordered`).
pub fn lexicographical_compare_three_way<A, B>(
    c1: impl IntoIterator<Item = A>,
    c2: impl IntoIterator<Item = B>,
    mut compare: impl FnMut(&A, &B) -> Option<Ordering>,
) -> i32 {
    let mut first2 = c2.into_iter();
    let retval = 'compare: {
        for a in c1 {
            let Some(b) = first2.next() else {
                break 'compare Some(Ordering::Greater);
            };
            match compare(&a, &b) {
                Some(Ordering::Equal) => {}
                other => break 'compare other,
            }
        }
        // ( __first2 == __last2 ) <=> true
        Some(if first2.next().is_none() {
            Ordering::Equal
        } else {
            Ordering::Less
        })
    };
    match retval {
        Some(Ordering::Equal) => 0,
        Some(Ordering::Less) => -1,
        _ => 1,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ui_header::deferred_assert;

    #[test]
    fn pair_iteration_orders() {
        let mut calls = Vec::new();
        let mut v = [1, 2, 3, 4];
        let _ = adjacent_pairs(&mut v, |a, b| {
            calls.push((*a, *b));
            Ok::<(), ()>(())
        });
        assert_eq!(calls, [(1, 2), (2, 3), (3, 4)]);
        calls.clear();
        let _ = for_all_pairs(&mut v, |a, b| {
            calls.push((*a, *b));
            Ok::<(), ()>(())
        });
        assert_eq!(calls, [(1, 2), (1, 3), (1, 4), (2, 3), (2, 4), (3, 4)]);
        let mut pair = (5, 6);
        let _ = run_on_pair(&mut pair, |x| {
            *x = !*x;
            Ok::<(), ()>(())
        });
        assert_eq!(pair, (!5, !6));
    }

    #[test]
    fn wrapped_range() -> UiResult<()> {
        let mut never = deferred_assert;
        assert!(within_wrapped_range(370, 350, 10, 360, &mut never)?);
        assert!(!within_wrapped_range(180, 350, 10, 360, &mut never)?);
        assert!(within_wrapped_range(-5, -10, 10, 360, &mut never)?);
        assert_eq!(i32::add_while_negative(-360, 360)?, 0);
        assert_eq!(i32::add_while_negative(-1, 360)?, 359);
        assert_eq!(i32::subtract_while_at_least(i32::MAX, 1)?, 0);
        // -1e-20 + 360 rounds to 360, which the val loops then reduce to 0.
        assert!(within_wrapped_range(-1e-20, 0.0, 0.0, 360.0, &mut never)?);
        assert_eq!(
            within_wrapped_range(1e300, 0.0, 1.0, 1.0, &mut never),
            Err(NON_TERMINATING)
        );
        assert!(within_wrapped_range(0, 0, 0, 0, &mut never).is_err());
        let mut returning = |_: &WxAssert| Ok(());
        assert!(!within_wrapped_range(
            0.0,
            0.0,
            0.0,
            f64::NAN,
            &mut returning
        )?);
        Ok(())
    }

    #[test]
    fn unique_and_subsets() -> UiResult<()> {
        let mut v = vec![1, 1, 2, 2, 2, 3, 1, 1];
        remove_duplicates(&mut v);
        assert_eq!(v, [1, 2, 3, 1]);
        let mut seen = Vec::new();
        let mut v = vec![1, 4, 2, 5, 8];
        remove_duplicates_by(&mut v, |a, b| {
            seen.push((*a, *b));
            a % 3 == b % 3
        });
        assert_eq!(v, [1, 2]);
        assert_eq!(seen, [(1, 4), (1, 2), (2, 5), (2, 8)]);
        assert_eq!(longest_common_subset(&[1, 2, 3, 4], &[9, 2, 3, 7])?, 2);
        assert_eq!(longest_common_subset::<i32>(&[], &[1])?, 0);
        assert!(signbit(-1i64) && !signbit(0u8));
        Ok(())
    }

    #[test]
    fn three_way() {
        let cmp = |a: &f64, b: &f64| a.partial_cmp(b);
        assert_eq!(
            lexicographical_compare_three_way([1.0], [1.0, 2.0], cmp),
            -1
        );
        assert_eq!(lexicographical_compare_three_way([1.0, 2.0], [1.0], cmp), 1);
        assert_eq!(lexicographical_compare_three_way([-0.0], [0.0], cmp), 0);
        assert_eq!(lexicographical_compare_three_way([f64::NAN], [0.0], cmp), 1);
        assert_eq!(lexicographical_compare_three_way([0.0], [f64::NAN], cmp), 1);
    }

    #[test]
    fn casts() {
        assert_eq!(
            StaticCast::<i32>::static_cast(-2147483648.9f64),
            Ok(i32::MIN)
        );
        assert!(StaticCast::<i32>::static_cast(-2147483649.0f64).is_err());
        assert!(StaticCast::<i32>::static_cast(2147483648.0f64).is_err());
        assert!(StaticCast::<i32>::static_cast(f64::NAN).is_err());
        assert_eq!(StaticCast::<i32>::static_cast(1i64 << 32 | 5), Ok(5));
        assert_eq!(pair_contains(&(1, 2), 2.5f64), Ok(true));
    }
}
