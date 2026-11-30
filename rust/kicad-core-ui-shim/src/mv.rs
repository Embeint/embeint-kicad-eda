// SPDX-License-Identifier: GPL-3.0-or-later
//! The `multivector.h` script: `MULTIVECTOR<ITEM, 1, 4>` ("A") and `MULTIVECTOR<ITEM, 10, 12>`
//! ("B") over a recording item, as the C++ adapter instantiates them.
//!
//! The harness keeps what the adapter keeps for refusing undefined steps: each iterator's bucket
//! and position while valid, and each bucket's `std::vector` capacity (libstdc++ grows a full
//! vector to `size + max( size, 1 )`), so a `push_back` invalidates exactly the iterators the
//! reference's reallocation (or past-the-end rule) does.

use std::cell::RefCell;
use std::collections::BTreeMap;
use std::rc::Rc;

use kicad_core::multivector::{
    ConstIter, ContainerId, Iter, MultiVector, MultivectorItem, UNDEFINED_TYPE,
};
use kicad_core::ui_header::UiHeaderError;
use serde_json::{json, Value};

use crate::{
    check_keys, integer_in, narrow, read_array, read_bool, read_i32, read_id, read_text, undefined,
    AssertHost, Assertions, Res, MAX_ID, MAX_ITEMS, MAX_STEPS,
};

type Events = Rc<RefCell<Vec<Value>>>;

/// The recording item: `Type()`, `<`, `==` and the destructor append events.
pub(crate) struct Item {
    id: i64,
    kind: i32,
    key: i32,
    events: Events,
}

impl MultivectorItem for Item {
    fn item_type(&self) -> i32 {
        self.events.borrow_mut().push(json!(["type", self.id]));
        self.kind
    }

    fn less(&self, other: &Self) -> bool {
        self.events
            .borrow_mut()
            .push(json!(["less", self.id, other.id]));
        self.key < other.key
    }

    fn equal(&self, other: &Self) -> bool {
        self.events
            .borrow_mut()
            .push(json!(["equal", self.id, other.id]));
        self.key == other.key
    }
}

impl Drop for Item {
    fn drop(&mut self) {
        self.events.borrow_mut().push(json!(["delete", self.id]));
    }
}

type MvA = MultiVector<Item, 1, 4>;
type MvB = MultiVector<Item, 10, 12>;

enum Container {
    A(MvA),
    B(MvB),
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Inst {
    A,
    B,
}

#[derive(Clone, Copy)]
enum AnyIter {
    Mutable(Iter),
    Const(ConstIter),
}

#[derive(Clone, Copy)]
struct IterRecord {
    inst: Inst,
    it: AnyIter,
    container: i64,
    slot: usize,
    position: usize,
    singular: bool,
}

struct ContainerRecord {
    mv: Option<Container>,
    /// The libstdc++ capacity of each bucket's pointer vector.
    capacity: Vec<usize>,
}

impl Container {
    fn inst(&self) -> Inst {
        match self {
            Self::A(_) => Inst::A,
            Self::B(_) => Inst::B,
        }
    }

    fn first(&self) -> i32 {
        match self {
            Self::A(_) => MvA::FIRST_TYPE,
            Self::B(_) => MvB::FIRST_TYPE,
        }
    }

    fn last(&self) -> i32 {
        match self {
            Self::A(_) => MvA::LAST_TYPE,
            Self::B(_) => MvB::LAST_TYPE,
        }
    }

    fn types_count(&self) -> usize {
        usize::try_from(self.last() - self.first() + 1).unwrap_or(0)
    }

    fn slot_of(&self, a_type: i32) -> usize {
        if a_type < self.first() || a_type > self.last() {
            0
        } else {
            usize::try_from(a_type - self.first()).unwrap_or(0)
        }
    }

    /// The size of a bucket, read without asserting (an in-range `operator[]` call).
    fn bucket_len(&self, slot: usize) -> usize {
        let t = self.first() + i32::try_from(slot).unwrap_or(0);
        let mut never = |_: &kicad_core::ui_header::WxAssert| Ok(());
        match self {
            Self::A(mv) => mv.index_const(t, &mut never).map(Vec::len).unwrap_or(0),
            Self::B(mv) => mv.index_const(t, &mut never).map(Vec::len).unwrap_or(0),
        }
    }
}

struct Script {
    events: Events,
    host: Assertions,
    containers: BTreeMap<i64, ContainerRecord>,
    iters: BTreeMap<i64, IterRecord>,
    items: std::collections::BTreeSet<i64>,
}

impl Script {
    fn container(&self, step: &Value, name: &str) -> Res<i64> {
        let id = read_id(step, name)?;
        let record = self.containers.get(&id).ok_or("unknown container")?;
        if record.mv.is_none() {
            return undefined("using a destroyed container");
        }
        Ok(id)
    }

    fn mv(&mut self, id: i64) -> Res<&mut Container> {
        self.containers
            .get_mut(&id)
            .and_then(|r| r.mv.as_mut())
            .ok_or_else(|| "unknown container".into())
    }

    fn iterator(&self, step: &Value, name: &str) -> Res<(i64, IterRecord)> {
        let id = read_id(step, name)?;
        let record = *self.iters.get(&id).ok_or("unknown iterator")?;
        if self
            .containers
            .get(&record.container)
            .is_none_or(|c| c.mv.is_none())
        {
            return undefined("iterator of a destroyed container");
        }
        Ok((id, record))
    }

    fn require_valid(record: &IterRecord) -> Res<()> {
        if record.singular {
            return undefined("invalidated iterator");
        }
        Ok(())
    }

    fn invalidate(&mut self, container: i64, slot: usize, from: usize) {
        for record in self.iters.values_mut() {
            if record.container == container && record.slot == slot && record.position >= from {
                record.singular = true;
            }
        }
    }

    /// Records an iterator the reference produced and reports its state.
    fn store(&mut self, id: i64, inst: Inst, it: AnyIter) -> Res<()> {
        let (parent, cur_type, filter, position) = match it {
            AnyIter::Mutable(i) => (i.parent(), i.cur_type(), i.filter(), i.position()),
            AnyIter::Const(i) => (i.parent(), i.cur_type(), i.filter(), i.position()),
        };
        let container: i64 = i64::try_from(parent.0).map_err(|_| "invalid parent")?;
        let slot = self.mv(container)?.slot_of(cur_type);
        self.iters.insert(
            id,
            IterRecord {
                inst,
                it,
                container,
                slot,
                position,
                singular: false,
            },
        );
        self.events
            .borrow_mut()
            .push(json!(["iter", id, container, cur_type, filter, position]));
        Ok(())
    }

    fn size_at(&mut self, record: &IterRecord) -> Res<usize> {
        Ok(self.mv(record.container)?.bucket_len(record.slot))
    }

    fn step(&mut self, step: &Value) -> Res<()> {
        let call = read_text(step, "call")?;
        let host = self.host.clone();
        let mut on_assert = |at: &kicad_core::ui_header::WxAssert| host.on_assert(at);
        match call {
            "new" => {
                check_keys(step, &["call", "c", "inst"])?;
                let id = read_id(step, "c")?;
                let inst = read_text(step, "inst")?;
                if self.containers.contains_key(&id) {
                    return Err("container id in use".into());
                }
                let cid = ContainerId(u64::try_from(id).map_err(|_| "invalid id")?);
                let mv = match inst {
                    "A" => Container::A(MvA::new(cid)?),
                    "B" => Container::B(MvB::new(cid)?),
                    _ => return Err("unknown instantiation".into()),
                };
                let capacity = vec![0; mv.types_count()];
                self.containers.insert(
                    id,
                    ContainerRecord {
                        mv: Some(mv),
                        capacity,
                    },
                );
            }
            "push_back" => {
                check_keys(step, &["call", "c", "item"])?;
                let cid = self.container(step, "c")?;
                let item = read_array(step, "item", 3)?;
                let [id, kind, key] = &item[..] else {
                    return Err("expected item".into());
                };
                let id: i64 = narrow(integer_in(id, 0, MAX_ID.into(), "item")?)?;
                let kind: i32 =
                    narrow(integer_in(kind, i32::MIN.into(), i32::MAX.into(), "item")?)?;
                let key: i32 = narrow(integer_in(key, i32::MIN.into(), i32::MAX.into(), "item")?)?;
                if !self.items.insert(id) {
                    return Err("duplicate item id".into());
                }
                if self.items.len() > MAX_ITEMS {
                    return Err("harness limit: too many items".into());
                }
                let mv = self.mv(cid)?;
                let slot = mv.slot_of(kind);
                let len = mv.bucket_len(slot);
                let record = self.containers.get_mut(&cid).ok_or("unknown container")?;
                let cap = record.capacity.get_mut(slot).ok_or("invalid bucket")?;
                let from = if len == *cap {
                    *cap = len + len.max(1);
                    0
                } else {
                    len
                };
                self.invalidate(cid, slot, from);
                let item = Item {
                    id,
                    kind,
                    key,
                    events: self.events.clone(),
                };
                match self.mv(cid)? {
                    Container::A(mv) => mv.push_back(item, &mut on_assert)?,
                    Container::B(mv) => mv.push_back(item, &mut on_assert)?,
                }
            }
            "begin" | "end" => {
                check_keys(step, &["call", "c", "type", "const", "i"])?;
                let cid = self.container(step, "c")?;
                let a_type = read_i32(step, "type")?;
                let constant = read_bool(step, "const")?;
                let iid = read_id(step, "i")?;
                let at_end = call == "end";
                let (inst, it) = match self.mv(cid)? {
                    Container::A(mv) => {
                        (Inst::A, make(mv, a_type, constant, at_end, &mut on_assert)?)
                    }
                    Container::B(mv) => {
                        (Inst::B, make(mv, a_type, constant, at_end, &mut on_assert)?)
                    }
                };
                self.store(iid, inst, it)?;
            }
            "inc" => {
                check_keys(step, &["call", "i"])?;
                let (iid, record) = self.iterator(step, "i")?;
                Self::require_valid(&record)?;
                let mut it = record.it;
                match (self.mv(record.container)?, &mut it) {
                    (Container::A(mv), AnyIter::Mutable(i)) => mv.increment(i, &mut on_assert)?,
                    (Container::A(mv), AnyIter::Const(i)) => mv.increment(i, &mut on_assert)?,
                    (Container::B(mv), AnyIter::Mutable(i)) => mv.increment(i, &mut on_assert)?,
                    (Container::B(mv), AnyIter::Const(i)) => mv.increment(i, &mut on_assert)?,
                }
                self.store(iid, record.inst, it)?;
            }
            "deref" | "arrow" => {
                check_keys(step, &["call", "i"])?;
                let (_, record) = self.iterator(step, "i")?;
                Self::require_valid(&record)?;
                if record.position >= self.size_at(&record)? {
                    return undefined("dereferencing the end of a bucket");
                }
                let (id, kind, key) = match (self.mv(record.container)?, &record.it) {
                    (Container::A(mv), AnyIter::Mutable(i)) => fields(mv.get(i)?),
                    (Container::A(mv), AnyIter::Const(i)) => fields(mv.get(i)?),
                    (Container::B(mv), AnyIter::Mutable(i)) => fields(mv.get(i)?),
                    (Container::B(mv), AnyIter::Const(i)) => fields(mv.get(i)?),
                };
                self.events
                    .borrow_mut()
                    .push(json!(["item", id, kind, key]));
            }
            "ne" => {
                check_keys(step, &["call", "i", "j"])?;
                let (_, a) = self.iterator(step, "i")?;
                let (_, b) = self.iterator(step, "j")?;
                let result = match (a.inst == b.inst, &a.it, &b.it) {
                    (true, AnyIter::Mutable(x), AnyIter::Mutable(y)) => {
                        compare(x.compares_positions(y), &a, &b)?;
                        x.not_equal(y)
                    }
                    (true, AnyIter::Const(x), AnyIter::Const(y)) => {
                        compare(x.compares_positions(y), &a, &b)?;
                        x.not_equal(y)
                    }
                    _ => return Err("iterator types differ".into()),
                };
                self.events.borrow_mut().push(json!(["ne", result]));
            }
            "copy" => {
                check_keys(step, &["call", "i", "j"])?;
                let jid = read_id(step, "j")?;
                let (_, record) = self.iterator(step, "i")?;
                Self::require_valid(&record)?;
                self.store(jid, record.inst, record.it)?;
            }
            "erase" => {
                check_keys(step, &["call", "c", "i", "j"])?;
                let target = self.container(step, "c")?;
                let jid = read_id(step, "j")?;
                let (_, record) = self.iterator(step, "i")?;
                let target_inst = self.mv(target)?.inst();
                let AnyIter::Mutable(it) = record.it else {
                    return Err("iterator types differ".into());
                };
                if target_inst != record.inst {
                    return Err("iterator types differ".into());
                }
                Self::require_valid(&record)?;
                if record.position >= self.size_at(&record)? {
                    return undefined("erasing the end of a bucket");
                }
                self.invalidate(record.container, record.slot, record.position);
                // erase works on the iterator's m_parent, whichever container receives the call.
                let out = match self.mv(record.container)? {
                    Container::A(mv) => mv.erase(&it, &mut on_assert)?,
                    Container::B(mv) => mv.erase(&it, &mut on_assert)?,
                };
                self.store(jid, record.inst, AnyIter::Mutable(out))?;
            }
            "clear" => {
                check_keys(step, &["call", "c", "type"])?;
                let cid = self.container(step, "c")?;
                let a_type = read_i32(step, "type")?;
                let mv = self.mv(cid)?;
                let slots: Vec<usize> = if a_type != UNDEFINED_TYPE {
                    vec![mv.slot_of(a_type)]
                } else {
                    (0..mv.types_count()).collect()
                };
                for slot in slots {
                    self.invalidate(cid, slot, 0);
                }
                match self.mv(cid)? {
                    Container::A(mv) => mv.clear(a_type, &mut on_assert)?,
                    Container::B(mv) => mv.clear(a_type, &mut on_assert)?,
                }
            }
            "size" | "empty" => {
                check_keys(step, &["call", "c", "type"])?;
                let cid = self.container(step, "c")?;
                let a_type = read_i32(step, "type")?;
                let event = match (self.mv(cid)?, call == "size") {
                    (Container::A(mv), true) => json!(["size", mv.size(a_type, &mut on_assert)?]),
                    (Container::B(mv), true) => json!(["size", mv.size(a_type, &mut on_assert)?]),
                    (Container::A(mv), false) => {
                        json!(["empty", mv.empty(a_type, &mut on_assert)?])
                    }
                    (Container::B(mv), false) => {
                        json!(["empty", mv.empty(a_type, &mut on_assert)?])
                    }
                };
                self.events.borrow_mut().push(event);
            }
            "sort" => {
                check_keys(step, &["call", "c"])?;
                let cid = self.container(step, "c")?;
                match self.mv(cid)? {
                    Container::A(mv) => mv.sort()?,
                    Container::B(mv) => mv.sort()?,
                }
            }
            "unique" => {
                check_keys(step, &["call", "c"])?;
                let cid = self.container(step, "c")?;
                let mv = self.mv(cid)?;
                let before: Vec<usize> = (0..mv.types_count()).map(|s| mv.bucket_len(s)).collect();
                match self.mv(cid)? {
                    Container::A(mv) => mv.unique()?,
                    Container::B(mv) => mv.unique()?,
                }
                for (slot, old) in before.into_iter().enumerate() {
                    if old > 1 {
                        let now = self.mv(cid)?.bucket_len(slot);
                        self.invalidate(cid, slot, now);
                    }
                }
            }
            "index" => {
                check_keys(step, &["call", "c", "type", "const"])?;
                let cid = self.container(step, "c")?;
                let a_type = read_i32(step, "type")?;
                let constant = read_bool(step, "const")?;
                let ids: Vec<i64> = match self.mv(cid)? {
                    Container::A(mv) => bucket_ids(mv, a_type, constant, &mut on_assert)?,
                    Container::B(mv) => bucket_ids(mv, a_type, constant, &mut on_assert)?,
                };
                self.events.borrow_mut().push(json!(["bucket", ids]));
            }
            "destroy" => {
                check_keys(step, &["call", "c"])?;
                let cid = self.container(step, "c")?;
                let record = self.containers.get_mut(&cid).ok_or("unknown container")?;
                drop(record.mv.take());
            }
            _ => return Err("unknown call".into()),
        }
        Ok(())
    }

    /// The containers still alive are destroyed in id order.
    fn finish(&mut self) {
        for record in self.containers.values_mut() {
            drop(record.mv.take());
        }
    }
}

fn fields(item: &Item) -> (i64, i32, i32) {
    (item.id, item.kind, item.key)
}

/// `operator!=` reads the positions only when parent, filter and type agree.
fn compare(positions: bool, a: &IterRecord, b: &IterRecord) -> Res<()> {
    if positions && (a.singular || b.singular) {
        return undefined("invalidated iterator");
    }
    Ok(())
}

fn make<const F: i32, const L: i32>(
    mv: &mut MultiVector<Item, F, L>,
    a_type: i32,
    constant: bool,
    at_end: bool,
    on_assert: &mut kicad_core::ui_header::OnAssert<'_>,
) -> Result<AnyIter, UiHeaderError> {
    Ok(match (constant, at_end) {
        (true, false) => AnyIter::Const(mv.begin_const(a_type, on_assert)?),
        (true, true) => AnyIter::Const(mv.end_const(a_type, on_assert)?),
        (false, false) => AnyIter::Mutable(mv.begin(a_type, on_assert)?),
        (false, true) => AnyIter::Mutable(mv.end(a_type, on_assert)?),
    })
}

fn bucket_ids<const F: i32, const L: i32>(
    mv: &mut MultiVector<Item, F, L>,
    a_type: i32,
    constant: bool,
    on_assert: &mut kicad_core::ui_header::OnAssert<'_>,
) -> Result<Vec<i64>, UiHeaderError> {
    let bucket = if constant {
        mv.index_const(a_type, on_assert)?
    } else {
        &*mv.index(a_type, on_assert)?
    };
    Ok(bucket.iter().map(|item| item.id).collect())
}

pub(crate) fn run(input: &Value, host: AssertHost) -> Res<Value> {
    check_keys(input, &["op", "steps"])?;
    let steps = read_array(input, "steps", MAX_STEPS)?;
    let events: Events = Rc::new(RefCell::new(Vec::new()));
    let mut script = Script {
        events: events.clone(),
        host: Assertions::new(host, events.clone()),
        containers: BTreeMap::new(),
        iters: BTreeMap::new(),
        items: std::collections::BTreeSet::new(),
    };
    for step in steps {
        script.step(step)?;
    }
    script.finish();
    drop(script);
    let events = events.borrow().clone();
    Ok(json!({"events": events}))
}
