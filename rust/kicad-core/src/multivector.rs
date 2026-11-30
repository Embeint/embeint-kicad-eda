// SPDX-License-Identifier: GPL-3.0-or-later
//! `libs/core/include/core/multivector.h`: `MULTIVECTOR<T, FIRST_TYPE_VAL, LAST_TYPE_VAL>` and
//! its flat `ITERATOR_BASE`, with the `boost::ptr_vector<T>` buckets as the pinned oracle's Boost
//! implements the operations the header calls.
//!
//! * A bucket is a `Vec<T>` owning its items, as `ptr_vector` owns its pointers. `clear()` and
//!   the destructor delete a bucket's items front to back (`remove_all`), and the container's
//!   buckets are destroyed last to first (an array member), which [`MultiVector`]'s `Drop`
//!   reproduces for items whose destructors are observable.
//! * `ptr_vector::sort()` is `std::sort` over the pointers with `std::less<T>` on the pointees:
//!   the accepted libstdc++ [`crate::stdalgo::sort`], so `T`'s `<` sees the reference's pairs.
//! * `ptr_vector::unique()` is Boost's own algorithm: each item equal (`std::equal_to<T>`) to
//!   the last kept one is deleted at once, then the survivors are compacted in order.
//! * `operator[]` with a type outside `[FIRST_TYPE, LAST_TYPE]` reaches `wxFAIL_MSG` and then uses
//!   `FIRST_TYPE`. Its non-const and const overloads assert at different lines; each body calls
//!   the overload the reference calls (`ITERATOR` the non-const one, `CONST_ITERATOR`, `size()`
//!   and the const `begin()`/`end()` the const one).
//!
//! An iterator holds no borrow: [`IteratorBase`] is the reference's state (`m_parent` as the
//! container's [`ContainerId`], `m_it` as a position in the bucket `operator[]( m_curType )`
//! designates, `m_filter`, `m_curType`) and the container is passed to each operation.
//! Invalidation is the caller's responsibility, as in the reference; a position past its bucket
//! is refused rather than read. Dereferencing or erasing at a bucket's end is undefined in the
//! reference and refused.

use crate::stdalgo::{self, StdAlgoError};
use crate::ui_header::{OnAssert, UiHeaderError, UiResult, WxAssert, FAIL_CONDITION};

/// `MULTIVECTOR::UNDEFINED_TYPE`: no specific type (the flat, unfiltered view).
pub const UNDEFINED_TYPE: i32 = 0;

/// `wxFAIL_MSG` in the non-const `operator[]`.
pub const INDEX_ASSERT: WxAssert = WxAssert {
    header: "multivector.h",
    line: 266,
    function: "operator[]",
    condition: FAIL_CONDITION,
    message: "Attempted access to type not within MULTIVECTOR",
};

/// `wxFAIL_MSG` in the const `operator[]`.
pub const INDEX_CONST_ASSERT: WxAssert = WxAssert {
    line: 279,
    ..INDEX_ASSERT
};

/// What the container requires of `T`.
pub trait MultivectorItem {
    /// `aItem->Type()`, which segregates items.
    fn item_type(&self) -> i32;
    /// `std::less<T>`: `*this < *other`.
    fn less(&self, other: &Self) -> bool;
    /// `std::equal_to<T>`: `*this == *other`.
    fn equal(&self, other: &Self) -> bool;
}

/// A container's identity (its address in the reference): what an iterator's `m_parent` holds,
/// compared by `operator!=` and used by `erase`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct ContainerId(pub u64);

/// `MULTIVECTOR::ITERATOR_BASE`: `ITERATOR` when `CONST` is false, `CONST_ITERATOR` when true.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct IteratorBase<const CONST: bool> {
    parent: ContainerId,
    it: usize,
    filter: bool,
    cur_type: i32,
}

/// `MULTIVECTOR::ITERATOR`.
pub type Iter = IteratorBase<false>;
/// `MULTIVECTOR::CONST_ITERATOR`.
pub type ConstIter = IteratorBase<true>;

impl<const CONST: bool> IteratorBase<CONST> {
    /// `m_parent`.
    pub fn parent(&self) -> ContainerId {
        self.parent
    }

    /// `m_it`, as a position in its bucket.
    pub fn position(&self) -> usize {
        self.it
    }

    /// `m_filter`.
    pub fn filter(&self) -> bool {
        self.filter
    }

    /// `m_curType`.
    pub fn cur_type(&self) -> i32 {
        self.cur_type
    }

    /// `operator!=( aOther )`: parents, then filters, then types, then positions.
    pub fn not_equal(&self, other: &Self) -> bool {
        if other.parent != self.parent {
            return true;
        }
        if other.filter != self.filter {
            return true;
        }
        if other.cur_type != self.cur_type {
            return true;
        }
        other.it != self.it
    }

    /// Whether `operator!=` compares the positions (`m_it`) of the two iterators: only then
    /// does it read both iterators' `m_it`.
    pub fn compares_positions(&self, other: &Self) -> bool {
        other.parent == self.parent
            && other.filter == self.filter
            && other.cur_type == self.cur_type
    }
}

/// `MULTIVECTOR<T, FIRST, LAST>`.
pub struct MultiVector<T: MultivectorItem, const FIRST: i32, const LAST: i32> {
    id: ContainerId,
    data: Vec<Vec<T>>,
}

impl<T: MultivectorItem, const FIRST: i32, const LAST: i32> MultiVector<T, FIRST, LAST> {
    /// `FIRST_TYPE`.
    pub const FIRST_TYPE: i32 = FIRST;
    /// `LAST_TYPE`.
    pub const LAST_TYPE: i32 = LAST;
    /// `TYPES_COUNT` (positive by the static assertions).
    pub const TYPES_COUNT: i32 = LAST - FIRST + 1;

    // static_assert( FIRST_TYPE_VAL > UNDEFINED_TYPE ) and ( FIRST_TYPE_VAL < LAST_TYPE_VAL ).
    const BOUNDS: () = assert!(FIRST > UNDEFINED_TYPE && FIRST < LAST);

    /// `MULTIVECTOR()`, with the identity its iterators record.
    ///
    /// # Errors
    /// [`UiHeaderError::Alloc`] if the buckets cannot be allocated.
    pub fn new(id: ContainerId) -> UiResult<Self> {
        let () = Self::BOUNDS;
        let count = Self::count();
        let mut data = Vec::new();
        data.try_reserve_exact(count)
            .map_err(|_| UiHeaderError::Alloc {
                upstream: "MULTIVECTOR::MULTIVECTOR",
            })?;
        data.resize_with(count, Vec::new);
        Ok(Self { id, data })
    }

    fn count() -> usize {
        usize::try_from(Self::TYPES_COUNT).unwrap_or(0)
    }

    /// The container's identity.
    pub fn id(&self) -> ContainerId {
        self.id
    }

    /// The bucket index `operator[]( a_type )` uses, after its assertion for a type out of range.
    fn resolve(a_type: i32, at: &WxAssert, on_assert: &mut OnAssert<'_>) -> UiResult<usize> {
        let a_type = if a_type < FIRST || a_type > LAST {
            on_assert(at)?;
            FIRST
        } else {
            a_type
        };
        Ok(Self::slot(a_type))
    }

    /// The bucket a stored iterator position belongs to: what `operator[]( m_curType )`
    /// returned when the position was made, without asserting again.
    fn slot(a_type: i32) -> usize {
        let a_type = if a_type < FIRST || a_type > LAST {
            FIRST
        } else {
            a_type
        };
        usize::try_from(i64::from(a_type) - i64::from(FIRST)).unwrap_or(0)
    }

    fn assert_site(constant: bool) -> &'static WxAssert {
        if constant {
            &INDEX_CONST_ASSERT
        } else {
            &INDEX_ASSERT
        }
    }

    /// The bucket at `index` (every index comes from `slot`/`resolve`, below `TYPES_COUNT`).
    fn bucket(&self, index: usize) -> &[T] {
        self.data.get(index).map(Vec::as_slice).unwrap_or(&[])
    }

    /// `operator[]( aType )`, the non-const overload.
    pub fn index(&mut self, a_type: i32, on_assert: &mut OnAssert<'_>) -> UiResult<&mut Vec<T>> {
        let index = Self::resolve(a_type, &INDEX_ASSERT, on_assert)?;
        self.data.get_mut(index).ok_or(MISSING_BUCKET)
    }

    /// `operator[]( aType ) const`.
    pub fn index_const(&self, a_type: i32, on_assert: &mut OnAssert<'_>) -> UiResult<&Vec<T>> {
        let index = Self::resolve(a_type, &INDEX_CONST_ASSERT, on_assert)?;
        self.data.get(index).ok_or(MISSING_BUCKET)
    }

    /// `push_back( aItem )`: `operator[]( aItem->Type() ).push_back( aItem )`.
    ///
    /// # Errors
    /// The host's assertion error, or [`UiHeaderError::Alloc`]; the item is then dropped.
    pub fn push_back(&mut self, item: T, on_assert: &mut OnAssert<'_>) -> UiResult<()> {
        let a_type = item.item_type();
        let bucket = self.index(a_type, on_assert)?;
        bucket.try_reserve(1).map_err(|_| UiHeaderError::Alloc {
            upstream: "boost::ptr_vector::push_back",
        })?;
        bucket.push(item);
        Ok(())
    }

    /// `first()`: the first non-empty type, or `FIRST_TYPE` if all are empty.
    fn first(&self) -> i32 {
        match self.data.iter().position(|bucket| !bucket.is_empty()) {
            Some(i) => FIRST + i32::try_from(i).unwrap_or(0),
            None => FIRST,
        }
    }

    /// `last()`: the last non-empty type, or `FIRST_TYPE` if all are empty.
    fn last(&self) -> i32 {
        match self.data.iter().rposition(|bucket| !bucket.is_empty()) {
            Some(i) => FIRST + i32::try_from(i).unwrap_or(0),
            None => FIRST,
        }
    }

    fn make<const CONST: bool>(
        &self,
        a_type: i32,
        at_end: bool,
        on_assert: &mut OnAssert<'_>,
    ) -> UiResult<IteratorBase<CONST>> {
        let bucket = if a_type != UNDEFINED_TYPE {
            a_type
        } else if at_end {
            self.last()
        } else {
            self.first()
        };
        let index = Self::resolve(bucket, Self::assert_site(CONST), on_assert)?;
        let it = if at_end { self.bucket(index).len() } else { 0 };
        Ok(IteratorBase {
            parent: self.id,
            it,
            filter: a_type != UNDEFINED_TYPE,
            cur_type: bucket,
        })
    }

    /// `begin( aType )`.
    pub fn begin(&mut self, a_type: i32, on_assert: &mut OnAssert<'_>) -> UiResult<Iter> {
        self.make(a_type, false, on_assert)
    }

    /// `end( aType )`.
    pub fn end(&mut self, a_type: i32, on_assert: &mut OnAssert<'_>) -> UiResult<Iter> {
        self.make(a_type, true, on_assert)
    }

    /// `begin( aType ) const`.
    pub fn begin_const(&self, a_type: i32, on_assert: &mut OnAssert<'_>) -> UiResult<ConstIter> {
        self.make(a_type, false, on_assert)
    }

    /// `end( aType ) const`.
    pub fn end_const(&self, a_type: i32, on_assert: &mut OnAssert<'_>) -> UiResult<ConstIter> {
        self.make(a_type, true, on_assert)
    }

    fn own<const CONST: bool>(&self, it: &IteratorBase<CONST>) -> UiResult<()> {
        if it.parent == self.id {
            Ok(())
        } else {
            Err(UiHeaderError::Undefined {
                upstream: "MULTIVECTOR::ITERATOR_BASE",
                reason: "the operation belongs to the iterator's m_parent; pass that container",
            })
        }
    }

    /// `validate()`: an unfiltered iterator at the end of its bucket moves to the beginning of
    /// the next non-empty bucket, if there is one.
    fn validate<const CONST: bool>(
        &self,
        it: &mut IteratorBase<CONST>,
        on_assert: &mut OnAssert<'_>,
    ) -> UiResult<()> {
        let site = Self::assert_site(CONST);
        if it.filter {
            return Ok(());
        }
        let index = Self::resolve(it.cur_type, site, on_assert)?;
        if it.it != self.bucket(index).len() {
            return Ok(());
        }
        let mut next_type = it.cur_type;
        loop {
            // do ++nextType; while( nextType <= LAST_TYPE && (*m_parent)[ nextType ].empty() );
            next_type = next_type.checked_add(1).ok_or(UiHeaderError::Undefined {
                upstream: "MULTIVECTOR::ITERATOR_BASE::validate",
                reason: "++nextType overflows int",
            })?;
            if next_type > LAST {
                break;
            }
            let index = Self::resolve(next_type, site, on_assert)?;
            if !self.bucket(index).is_empty() {
                break;
            }
        }
        if next_type <= LAST {
            // m_it = (*m_parent)[ m_curType ].begin(), in range here.
            let _ = Self::resolve(next_type, site, on_assert)?;
            it.cur_type = next_type;
            it.it = 0;
        }
        Ok(())
    }

    /// `ITERATOR_BASE::operator++()`.
    ///
    /// # Errors
    /// The host's assertion error; [`UiHeaderError::Undefined`] for an iterator of another
    /// container or a position past its bucket.
    pub fn increment<const CONST: bool>(
        &self,
        it: &mut IteratorBase<CONST>,
        on_assert: &mut OnAssert<'_>,
    ) -> UiResult<()> {
        self.own(it)?;
        let index = Self::resolve(it.cur_type, Self::assert_site(CONST), on_assert)?;
        let len = self.bucket(index).len();
        if it.it > len {
            return Err(PAST_THE_END);
        }
        if it.it != len {
            it.it += 1;
        }
        self.validate(it, on_assert)
    }

    /// `ITERATOR_BASE::operator*()` (and `operator->()`): the item at the position.
    ///
    /// # Errors
    /// [`UiHeaderError::Undefined`] at or past the end of the bucket.
    pub fn get<const CONST: bool>(&self, it: &IteratorBase<CONST>) -> UiResult<&T> {
        self.own(it)?;
        self.bucket(Self::slot(it.cur_type))
            .get(it.it)
            .ok_or(DEREFERENCE_END)
    }

    /// `ITERATOR::operator*()` with mutable access.
    pub fn get_mut(&mut self, it: &Iter) -> UiResult<&mut T> {
        self.own(it)?;
        self.data
            .get_mut(Self::slot(it.cur_type))
            .ok_or(MISSING_BUCKET)?
            .get_mut(it.it)
            .ok_or(DEREFERENCE_END)
    }

    /// `erase( aIterator )`: deletes the item, returns the copy of `aIterator` at the next item,
    /// validated.
    ///
    /// # Errors
    /// The host's assertion error; [`UiHeaderError::Undefined`] for the end position, a position
    /// past it, or an iterator of another container (whose `m_parent` the reference erases from).
    pub fn erase(&mut self, it: &Iter, on_assert: &mut OnAssert<'_>) -> UiResult<Iter> {
        self.own(it)?;
        let mut result = *it;
        let index = Self::resolve(it.cur_type, &INDEX_ASSERT, on_assert)?;
        let bucket = self.data.get_mut(index).ok_or(MISSING_BUCKET)?;
        if it.it >= bucket.len() {
            return Err(UiHeaderError::Undefined {
                upstream: "boost::ptr_vector::erase",
                reason: "erasing the end position",
            });
        }
        drop(bucket.remove(it.it));
        result.it = it.it;
        self.validate(&mut result, on_assert)?;
        Ok(result)
    }

    /// `clear( aType )`.
    pub fn clear(&mut self, a_type: i32, on_assert: &mut OnAssert<'_>) -> UiResult<()> {
        if a_type != UNDEFINED_TYPE {
            self.index(a_type, on_assert)?.clear();
        } else {
            for bucket in &mut self.data {
                bucket.clear();
            }
        }
        Ok(())
    }

    /// `size( aType ) const` (the reference's `size_t`).
    pub fn size(&self, a_type: i32, on_assert: &mut OnAssert<'_>) -> UiResult<u64> {
        if a_type != UNDEFINED_TYPE {
            Ok(len64(self.index_const(a_type, on_assert)?.len()))
        } else {
            Ok(self.data.iter().map(|bucket| len64(bucket.len())).sum())
        }
    }

    /// `empty( aType ) const`.
    pub fn empty(&self, a_type: i32, on_assert: &mut OnAssert<'_>) -> UiResult<bool> {
        Ok(self.size(a_type, on_assert)? == 0)
    }

    /// `sort()`: each bucket with `std::sort` and `std::less<T>`.
    ///
    /// # Errors
    /// [`UiHeaderError::Undefined`] if `T`'s `<` is not a strict weak ordering and libstdc++'s
    /// unguarded loops would leave the range.
    pub fn sort(&mut self) -> UiResult<()> {
        for bucket in &mut self.data {
            stdalgo::sort::<T, _, core::convert::Infallible>(bucket, &mut |a: &T, b: &T| a.less(b))
                .map_err(|error| match error {
                    StdAlgoError::InvalidOrdering => UiHeaderError::Undefined {
                        upstream: "std::sort",
                        reason: "std::less<T> is not a strict weak ordering",
                    },
                    StdAlgoError::Predicate(never) => match never {},
                })?;
        }
        Ok(())
    }

    /// `unique()`: Boost's `ptr_vector::unique()` on each bucket holding more than one item.
    ///
    /// # Errors
    /// [`UiHeaderError::Alloc`] if the compacted bucket cannot be allocated.
    pub fn unique(&mut self) -> UiResult<()> {
        for bucket in &mut self.data {
            if bucket.len() <= 1 {
                continue;
            }
            let items = core::mem::take(bucket);
            let mut kept: Vec<T> = Vec::new();
            kept.try_reserve_exact(items.len())
                .map_err(|_| UiHeaderError::Alloc {
                    upstream: "boost::ptr_vector::unique",
                })?;
            for next in items {
                // if( comp( *prev, *next ) ) delete next; else prev = next;
                match kept.last() {
                    Some(prev) if prev.equal(&next) => drop(next),
                    _ => kept.push(next),
                }
            }
            *bucket = kept;
        }
        Ok(())
    }
}

fn len64(len: usize) -> u64 {
    u64::try_from(len).unwrap_or(u64::MAX)
}

const MISSING_BUCKET: UiHeaderError = UiHeaderError::Undefined {
    upstream: "MULTIVECTOR::operator[]",
    reason: "no such bucket",
};

const PAST_THE_END: UiHeaderError = UiHeaderError::Undefined {
    upstream: "MULTIVECTOR::ITERATOR_BASE::operator++",
    reason: "the position is past the end of its bucket",
};

const DEREFERENCE_END: UiHeaderError = UiHeaderError::Undefined {
    upstream: "MULTIVECTOR::ITERATOR_BASE::operator*",
    reason: "dereferencing the end of a bucket",
};

impl<T: MultivectorItem, const FIRST: i32, const LAST: i32> Drop for MultiVector<T, FIRST, LAST> {
    /// `~MULTIVECTOR()`: the `m_data` array's elements are destroyed last to first, each
    /// `ptr_vector` deleting its items front to back.
    fn drop(&mut self) {
        for bucket in self.data.iter_mut().rev() {
            bucket.clear();
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ui_header::deferred_assert;
    use std::cell::RefCell;
    use std::rc::Rc;

    struct Item {
        id: u32,
        kind: i32,
        key: i32,
        log: Rc<RefCell<Vec<String>>>,
    }

    impl MultivectorItem for Item {
        fn item_type(&self) -> i32 {
            self.kind
        }
        fn less(&self, other: &Self) -> bool {
            self.key < other.key
        }
        fn equal(&self, other: &Self) -> bool {
            self.key == other.key
        }
    }

    impl Drop for Item {
        fn drop(&mut self) {
            self.log.borrow_mut().push(format!("delete {}", self.id));
        }
    }

    type Mv = MultiVector<Item, 1, 4>;

    #[test]
    fn flat_iteration_skips_empty_buckets() -> UiResult<()> {
        let log = Rc::new(RefCell::new(Vec::new()));
        let mut a = deferred_assert;
        let mut mv = Mv::new(ContainerId(1))?;
        for (id, kind, key) in [(1, 3, 0), (2, 1, 0), (3, 3, 0), (4, 4, 0)] {
            let log = log.clone();
            mv.push_back(Item { id, kind, key, log }, &mut a)?;
        }
        let mut it = mv.begin(UNDEFINED_TYPE, &mut a)?;
        let end = mv.end(UNDEFINED_TYPE, &mut a)?;
        let mut seen = Vec::new();
        while it.not_equal(&end) {
            seen.push(mv.get(&it)?.id);
            mv.increment(&mut it, &mut a)?;
        }
        assert_eq!(seen, [2, 1, 3, 4]);
        let it = mv.begin(3, &mut a)?;
        let next = mv.erase(&it, &mut a)?;
        assert_eq!(mv.get(&next)?.id, 3);
        assert_eq!(mv.size(UNDEFINED_TYPE, &mut a)?, 3);
        drop(mv);
        assert_eq!(
            *log.borrow(),
            ["delete 1", "delete 4", "delete 3", "delete 2"]
        );
        Ok(())
    }

    #[test]
    fn out_of_range_types_assert_and_use_the_first_bucket() -> UiResult<()> {
        let mut seen = Vec::new();
        let mut record = |at: &WxAssert| {
            seen.push(at.line);
            Ok(())
        };
        let mut mv = Mv::new(ContainerId(2))?;
        assert_eq!(mv.size(9, &mut record)?, 0);
        let _ = mv.begin(-1, &mut record)?;
        assert_eq!(seen, [279, 266]);
        assert!(mv.size(9, &mut deferred_assert).is_err());
        Ok(())
    }
}
