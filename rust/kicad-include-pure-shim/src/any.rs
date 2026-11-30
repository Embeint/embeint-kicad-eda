// SPDX-License-Identifier: GPL-3.0-or-later
//! The `any` request: a `ki::any` program over slots (the C++ adapter's
//! `std::vector<std::optional<ki::any>>`) holding `int`, `double`, `std::vector<int>` and the
//! adapter's recording types `SMALL`, `BIG` and `THROWING_MOVE`, which log their
//! constructions, copies, moves and destructions to the case's event log. "module" objects
//! are made by [`MODULE`], the adapter's second ki::any module
//! (`reference/include_pure_p003_any_module.cpp`), whose managers are not the adapter's; its
//! "probe" object is [`ModuleProbe`], a distinct C++ type that shares the mangled name (so the
//! `hash_code`) of the adapter's [`Probe`], which the "probe" pointer cast observes without
//! reading through it.

use std::cell::RefCell;
use std::rc::Rc;

use kicad_include_pure::ki_any::{
    any_cast_copy, any_cast_move, any_cast_mut, any_cast_ptr, any_cast_ptr_mut, any_cast_ref,
    make_any, make_any_il, swap, AnyError, AnyType, CastTarget, Const, KiAny, Module, Thrown,
    TypeInfo, UndefinedAccess,
};
use serde_json::{json, Value};

use crate::{bits, boolean, bounded, decode_bits, get, ints, keys, list, object, op, string};
use crate::{int, Error, Obj, Res};

const MAX_SLOTS: i32 = 8;
const MAX_VECTOR: usize = 64;
const DISENGAGED: &str = "disengaged";

/// The adapter's second ki::any module, with its own manager instantiations.
const MODULE: Module = Module::new(1);

/// The case's event log, shared by every recording object of the case.
pub(crate) type Log = Rc<RefCell<Vec<Value>>>;

/// `int` (4 bytes, nothrow move: internal storage).
#[derive(Debug)]
pub(crate) struct Int(i32);

impl AnyType for Int {
    const TYPE: TypeInfo = TypeInfo::new("i");
    const SIZE: usize = 4;
    const ALIGN: usize = 4;
    const NOTHROW_MOVE: bool = true;
    fn copy(&self) -> Result<Self, Thrown> {
        Ok(Self(self.0))
    }
    fn take(&mut self) -> Result<Self, Thrown> {
        Ok(Self(self.0))
    }
    fn destroy(self) {}
}

/// `double` (8 bytes: internal storage).
#[derive(Debug)]
pub(crate) struct Double(f64);

impl AnyType for Double {
    const TYPE: TypeInfo = TypeInfo::new("d");
    const SIZE: usize = 8;
    const ALIGN: usize = 8;
    const NOTHROW_MOVE: bool = true;
    fn copy(&self) -> Result<Self, Thrown> {
        Ok(Self(self.0))
    }
    fn take(&mut self) -> Result<Self, Thrown> {
        Ok(Self(self.0))
    }
    fn destroy(self) {}
}

/// `std::vector<int>` (24 bytes: external storage); a moved-from vector is empty.
#[derive(Debug)]
pub(crate) struct Vector(Vec<i32>);

impl AnyType for Vector {
    const TYPE: TypeInfo = TypeInfo::new("St6vectorIiSaIiEE");
    const SIZE: usize = 24;
    const ALIGN: usize = 8;
    const NOTHROW_MOVE: bool = true;
    fn copy(&self) -> Result<Self, Thrown> {
        Ok(Self(self.0.clone()))
    }
    fn take(&mut self) -> Result<Self, Thrown> {
        Ok(Self(std::mem::take(&mut self.0)))
    }
    fn destroy(self) {}
}

/// `namespace { struct Probe { int value; }; }` (4 bytes: internal storage): a class type
/// with internal linkage, so `name()` drops the `*` of its mangled name.
macro_rules! probe_type {
    ($(#[$doc:meta])* $name:ident) => {
        $(#[$doc])*
        #[derive(Debug)]
        pub(crate) struct $name(i32);

        impl AnyType for $name {
            const TYPE: TypeInfo = TypeInfo::new("*N12_GLOBAL__N_15ProbeE");
            const SIZE: usize = 4;
            const ALIGN: usize = 4;
            const NOTHROW_MOVE: bool = true;
            fn copy(&self) -> Result<Self, Thrown> {
                Ok(Self(self.0))
            }
            fn take(&mut self) -> Result<Self, Thrown> {
                Ok(Self(self.0))
            }
            fn destroy(self) {}
        }
    };
}

probe_type!(
    /// The adapter's own anonymous-namespace `Probe`, only ever a pointer `any_cast` target.
    Probe
);
probe_type!(
    /// The second module's anonymous-namespace `Probe`: another C++ type than [`Probe`], with
    /// the same mangled name, so the same `hash_code`, and the module's own managers.
    ModuleProbe
);

/// The adapter's recording types: `K` 0 is `SMALL` (8 bytes, `noexcept` move: internal), 1
/// `BIG` (16 bytes: external), 2 `THROWING_MOVE` (8 bytes, potentially throwing move:
/// external). `flags` bit 0 marks a moved-from object, bit 1 a poisoned one.
#[derive(Debug)]
pub(crate) struct Rec<const K: u8> {
    value: i32,
    copies: u8,
    moves: u8,
    flags: u8,
    extra: [i32; 2],
    log: Log,
}

pub(crate) type Small = Rec<0>;
pub(crate) type Big = Rec<1>;
pub(crate) type ThrowingMove = Rec<2>;

impl<const K: u8> Rec<K> {
    const NAME: &'static str = match K {
        0 => "SMALL",
        1 => "BIG",
        _ => "THROWING_MOVE",
    };

    fn event(&self, what: &str, state: Value) {
        self.log.borrow_mut().push(json!([Self::NAME, what, state]));
    }

    fn state(&self) -> Value {
        if K == 1 {
            json!([
                self.value,
                self.copies,
                self.moves,
                self.flags,
                self.extra[0],
                self.extra[1]
            ])
        } else {
            json!([self.value, self.copies, self.moves, self.flags])
        }
    }

    /// `T( int aValue, bool aPoison )`.
    fn new(value: i32, poison: bool, log: &Log) -> Self {
        let this = Self {
            value,
            copies: 0,
            moves: 0,
            flags: if poison { 2 } else { 0 },
            extra: [0, 0],
            log: log.clone(),
        };
        this.event("construct", this.state());
        this
    }

    fn poisoned(&self, what: &str) -> Thrown {
        Thrown {
            kind: "poisoned",
            what: format!("poisoned {} {what}", Self::NAME),
        }
    }
}

impl Big {
    /// `BIG( std::initializer_list<int> aList, int aValue, bool aPoison )`.
    fn new_il(list: &[i32], value: i32, poison: bool, log: &Log) -> Self {
        let this = Self {
            value,
            copies: 0,
            moves: 0,
            flags: if poison { 2 } else { 0 },
            extra: [
                i32::try_from(list.len()).unwrap_or(i32::MAX),
                list.first().copied().unwrap_or(0),
            ],
            log: log.clone(),
        };
        this.event("construct_il", this.state());
        this
    }
}

impl<const K: u8> AnyType for Rec<K> {
    const TYPE: TypeInfo = TypeInfo::new(match K {
        0 => "N17include_pure_p0035SMALLE",
        1 => "N17include_pure_p0033BIGE",
        _ => "N17include_pure_p00313THROWING_MOVEE",
    });
    const SIZE: usize = if K == 1 { 16 } else { 8 };
    const ALIGN: usize = 4;
    const NOTHROW_MOVE: bool = K != 2;

    fn copy(&self) -> Result<Self, Thrown> {
        if self.flags & 2 != 0 {
            self.event("copy_throw", self.state());
            return Err(self.poisoned("copy"));
        }
        let copy = Self {
            value: self.value,
            copies: self.copies.wrapping_add(1),
            moves: self.moves,
            flags: self.flags & 2,
            extra: self.extra,
            log: self.log.clone(),
        };
        copy.event("copy", copy.state());
        Ok(copy)
    }

    fn take(&mut self) -> Result<Self, Thrown> {
        if K == 2 && self.flags & 2 != 0 {
            self.event("move_throw", self.state());
            return Err(self.poisoned("move"));
        }
        let moved = Self {
            value: self.value,
            copies: self.copies,
            moves: self.moves.wrapping_add(1),
            flags: self.flags & 2,
            extra: self.extra,
            log: self.log.clone(),
        };
        self.flags |= 1;
        moved.event("move", moved.state());
        Ok(moved)
    }

    fn destroy(self) {
        self.event("destroy", self.state());
    }
}

/// `int[2]` as a pointer `any_cast` target: not decayed.
struct IntArray2;
impl CastTarget for IntArray2 {
    type Value = ();
    const TYPE: TypeInfo = TypeInfo::new("A2_i");
    const DECAYED: bool = false;
    // Never consulted: any_caster rejects the target first.
    const INTERNAL_STORAGE: bool = false;
}

/// `int()` as a pointer `any_cast` target: not an object type.
struct Function;
impl CastTarget for Function {
    type Value = ();
    const TYPE: TypeInfo = TypeInfo::new("FivE");
    const IS_OBJECT: bool = false;
    // Never consulted: any_cast returns nullptr first.
    const INTERNAL_STORAGE: bool = false;
}

/// `std::unique_ptr<int>` as a pointer `any_cast` target: not copy constructible.
struct UniquePtr;
impl CastTarget for UniquePtr {
    type Value = ();
    const TYPE: TypeInfo = TypeInfo::new("St10unique_ptrIiSt14default_deleteIiEE");
    const COPY_CONSTRUCTIBLE: bool = false;
    // Never consulted: any_caster rejects the target first.
    const INTERNAL_STORAGE: bool = false;
}

trait State {
    fn state_json(&self) -> Value;
}
impl State for Int {
    fn state_json(&self) -> Value {
        json!(self.0)
    }
}
impl State for Double {
    fn state_json(&self) -> Value {
        bits(self.0)
    }
}
impl State for Vector {
    fn state_json(&self) -> Value {
        json!(self.0)
    }
}
impl<const K: u8> State for Rec<K> {
    fn state_json(&self) -> Value {
        self.state()
    }
}

fn thrown(e: AnyError) -> Res<Value> {
    match e {
        AnyError::BadAnyCast(b) => Ok(json!({"thrown": "bad_any_cast", "what": b.what()})),
        AnyError::Thrown(t) => Ok(json!({"thrown": t.kind, "what": t.what})),
        AnyError::Undefined(u) => Err(Error::from(u.what())),
        AnyError::Terminate => Err(Error::from("std::terminate")),
    }
}

fn guarded(r: Result<Value, AnyError>) -> Res<Value> {
    r.or_else(thrown)
}

fn record_type(t: &str) -> bool {
    matches!(t, "SMALL" | "BIG" | "THROWING_MOVE")
}

fn read_type(v: &Value) -> Res<&str> {
    let t = string(v)?;
    if !matches!(t, "int" | "double" | "vector") && !record_type(t) {
        return Err("unknown type".into());
    }
    Ok(t)
}

fn read_target(v: &Value) -> Res<&str> {
    let t = string(v)?;
    if matches!(
        t,
        "const int" | "const SMALL" | "int[2]" | "function" | "unique_ptr" | "probe"
    ) {
        return Ok(t);
    }
    read_type(v)
}

fn read_vector(v: &Value) -> Res<Vec<i32>> {
    let v = ints(v)?;
    if v.len() > MAX_VECTOR {
        return Err("list too long".into());
    }
    Ok(v)
}

/// A decoded local object of the "value" form.
enum Local {
    Int(Int),
    Double(Double),
    Vector(Vector),
    Small(Small),
    Big(Big),
    ThrowingMove(ThrowingMove),
}

/// Decodes `args` for `type_` (the adapter's `withLocal` checks, in its order) without
/// constructing anything.
enum LocalArgs {
    Int(i32),
    Double(f64),
    Vector(Vec<i32>),
    Rec(u8, i32, bool),
}

fn local_args(type_: &str, args: &Value) -> Res<LocalArgs> {
    let args = object(args)?;
    Ok(match type_ {
        "int" => {
            keys(args, &["value"])?;
            LocalArgs::Int(int(&args["value"])?)
        }
        "double" => {
            keys(args, &["bits"])?;
            LocalArgs::Double(decode_bits(&args["bits"])?)
        }
        "vector" => {
            keys(args, &["list"])?;
            LocalArgs::Vector(read_vector(&args["list"])?)
        }
        t if record_type(t) => {
            keys(args, &["value", "poison"])?;
            let value = int(&args["value"])?;
            let poison = boolean(&args["poison"])?;
            let k = match t {
                "SMALL" => 0,
                "BIG" => 1,
                _ => 2,
            };
            LocalArgs::Rec(k, value, poison)
        }
        _ => return Err("unknown type".into()),
    })
}

fn make_local(args: LocalArgs, log: &Log) -> Local {
    match args {
        LocalArgs::Int(v) => Local::Int(Int(v)),
        LocalArgs::Double(v) => Local::Double(Double(v)),
        LocalArgs::Vector(v) => Local::Vector(Vector(v)),
        LocalArgs::Rec(0, v, p) => Local::Small(Small::new(v, p, log)),
        LocalArgs::Rec(1, v, p) => Local::Big(Big::new(v, p, log)),
        LocalArgs::Rec(_, v, p) => Local::ThrowingMove(ThrowingMove::new(v, p, log)),
    }
}

/// `any( std::forward<T>( local ) )`: the construction of an any from the passed local.
type MakeAny<'a> = dyn FnMut() -> Result<KiAny, AnyError> + 'a;

/// What a step does with the passed local.
type UseLocal<'a> = dyn FnMut(&mut MakeAny<'_>) -> Result<Value, AnyError> + 'a;

/// Pass `local` by copy (`rvalue` false) or by move to `use_`, which receives the
/// construction of the passed object; then destroy the local.
fn with_local(local: Local, rvalue: bool, use_: &mut UseLocal<'_>) -> Result<Value, AnyError> {
    fn pass<T: AnyType>(
        mut local: T,
        rvalue: bool,
        use_: &mut UseLocal<'_>,
    ) -> Result<Value, AnyError> {
        let result =
            use_(&mut || KiAny::with_value(|| if rvalue { local.take() } else { local.copy() }));
        local.destroy();
        result
    }
    match local {
        Local::Int(l) => pass(l, rvalue, use_),
        Local::Double(l) => pass(l, rvalue, use_),
        Local::Vector(l) => pass(l, rvalue, use_),
        Local::Small(l) => pass(l, rvalue, use_),
        Local::Big(l) => pass(l, rvalue, use_),
        Local::ThrowingMove(l) => pass(l, rvalue, use_),
    }
}

/// Decoded in-place constructor arguments (`withArgs`).
enum Args {
    Int(i32),
    Double(f64),
    Vector(usize, i32),
    Rec(u8, i32, bool),
}

fn in_place_args(type_: &str, args: &Value) -> Res<Args> {
    let args = object(args)?;
    Ok(match type_ {
        "int" => {
            keys(args, &["value"])?;
            Args::Int(int(&args["value"])?)
        }
        "double" => {
            keys(args, &["bits"])?;
            Args::Double(decode_bits(&args["bits"])?)
        }
        "vector" => {
            keys(args, &["count", "value"])?;
            let count = bounded(&args["count"], 0, MAX_VECTOR as i32)?;
            let value = int(&args["value"])?;
            Args::Vector(usize::try_from(count).unwrap_or(0), value)
        }
        t if record_type(t) => {
            keys(args, &["value", "poison"])?;
            let value = int(&args["value"])?;
            let poison = boolean(&args["poison"])?;
            let k = match t {
                "SMALL" => 0,
                "BIG" => 1,
                _ => 2,
            };
            Args::Rec(k, value, poison)
        }
        _ => return Err("unknown type".into()),
    })
}

/// Decoded initializer-list constructor arguments (`withList`).
enum ListArgs {
    Vector(Vec<i32>),
    Big(Vec<i32>, i32, bool),
}

fn list_args(type_: &str, args: &Value) -> Res<ListArgs> {
    let args = object(args)?;
    if type_ != "BIG" && type_ != "vector" {
        return Err("type has no initializer_list constructor".into());
    }
    if type_ == "BIG" {
        keys(args, &["list", "value", "poison"])?;
    } else {
        keys(args, &["list"])?;
    }
    let l = ints(&args["list"])?;
    if l.len() > 4 {
        return Err("list too long".into());
    }
    if type_ == "vector" {
        return Ok(ListArgs::Vector(l));
    }
    let value = int(&args["value"])?;
    let poison = boolean(&args["poison"])?;
    Ok(ListArgs::Big(l, value, poison))
}

/// A constructor of the contained object, in the three kinds of construction the program
/// uses.
fn construct_any(kind: &str, args: &Args, log: &Log) -> Result<KiAny, AnyError> {
    macro_rules! build {
        ($t:ty, $e:expr) => {
            if kind == "make_any" {
                make_any::<$t>(|| Ok($e))
            } else {
                KiAny::in_place::<$t>(|| Ok($e))
            }
        };
    }
    match *args {
        Args::Int(v) => build!(Int, Int(v)),
        Args::Double(v) => build!(Double, Double(v)),
        Args::Vector(n, v) => build!(Vector, Vector(vec![v; n])),
        Args::Rec(0, v, p) => build!(Small, Small::new(v, p, log)),
        Args::Rec(1, v, p) => build!(Big, Big::new(v, p, log)),
        Args::Rec(_, v, p) => build!(ThrowingMove, ThrowingMove::new(v, p, log)),
    }
}

fn construct_any_il(kind: &str, args: &ListArgs, log: &Log) -> Result<KiAny, AnyError> {
    match args {
        ListArgs::Vector(l) => {
            if kind == "make_any_il" {
                make_any_il::<Vector>(|| Ok(Vector(l.clone())))
            } else {
                KiAny::in_place_il::<Vector>(|| Ok(Vector(l.clone())))
            }
        }
        ListArgs::Big(l, v, p) => {
            if kind == "make_any_il" {
                make_any_il::<Big>(|| Ok(Big::new_il(l, *v, *p, log)))
            } else {
                KiAny::in_place_il::<Big>(|| Ok(Big::new_il(l, *v, *p, log)))
            }
        }
    }
}

fn emplace_state(x: &mut KiAny, args: &Args, log: &Log) -> Result<Value, AnyError> {
    Ok(match *args {
        Args::Int(v) => x.emplace::<Int>(|| Ok(Int(v)))?.state_json(),
        Args::Double(v) => x.emplace::<Double>(|| Ok(Double(v)))?.state_json(),
        Args::Vector(n, v) => x.emplace::<Vector>(|| Ok(Vector(vec![v; n])))?.state_json(),
        Args::Rec(0, v, p) => x
            .emplace::<Small>(|| Ok(Small::new(v, p, log)))?
            .state_json(),
        Args::Rec(1, v, p) => x.emplace::<Big>(|| Ok(Big::new(v, p, log)))?.state_json(),
        Args::Rec(_, v, p) => x
            .emplace::<ThrowingMove>(|| Ok(ThrowingMove::new(v, p, log)))?
            .state_json(),
    })
}

fn emplace_il_state(x: &mut KiAny, args: &ListArgs, log: &Log) -> Result<Value, AnyError> {
    Ok(match args {
        ListArgs::Vector(l) => x
            .emplace_il::<Vector>(|| Ok(Vector(l.clone())))?
            .state_json(),
        ListArgs::Big(l, v, p) => x
            .emplace_il::<Big>(|| Ok(Big::new_il(l, *v, *p, log)))?
            .state_json(),
    })
}

fn undefined(u: UndefinedAccess) -> Error {
    Error::from(u.what())
}

/// `pointee( any_cast<V>( any ) )`: `null` for `nullptr`, else the state read through the
/// pointer.
fn ptr_state<V: CastTarget>(any: Option<&mut KiAny>, is_const: bool) -> Res<Value>
where
    V::Value: State,
{
    Ok(if is_const {
        match any_cast_ptr::<V>(any.map(|a| &*a)).map_err(undefined)? {
            None => Value::Null,
            Some(p) => p.get().map_err(undefined)?.state_json(),
        }
    } else {
        match any_cast_ptr_mut::<V>(any).map_err(undefined)? {
            None => Value::Null,
            Some(p) => p.get().map_err(undefined)?.state_json(),
        }
    })
}

/// `any_cast<V>( any ) == nullptr`, observed without reading through the pointer: `null` or
/// `"non-null"`.
fn ptr_nonnull<V: CastTarget>(any: Option<&mut KiAny>, is_const: bool) -> Res<Value> {
    let nonnull = if is_const {
        any_cast_ptr::<V>(any.map(|a| &*a))
            .map_err(undefined)?
            .is_some()
    } else {
        any_cast_ptr_mut::<V>(any).map_err(undefined)?.is_some()
    };
    Ok(if nonnull {
        json!("non-null")
    } else {
        Value::Null
    })
}

fn cast_ptr(target: &str, any: Option<&mut KiAny>, is_const: bool) -> Res<Value> {
    match target {
        "const int" => ptr_state::<Const<Int>>(any, is_const),
        "const SMALL" => ptr_state::<Const<Small>>(any, is_const),
        "int[2]" => ptr_nonnull::<IntArray2>(any, is_const),
        "function" => ptr_nonnull::<Function>(any, is_const),
        "unique_ptr" => ptr_nonnull::<UniquePtr>(any, is_const),
        // The second module's Probe is another type: only the pointer is observed.
        "probe" => ptr_nonnull::<Probe>(any, is_const),
        "int" => ptr_state::<Int>(any, is_const),
        "double" => ptr_state::<Double>(any, is_const),
        "vector" => ptr_state::<Vector>(any, is_const),
        "SMALL" => ptr_state::<Small>(any, is_const),
        "BIG" => ptr_state::<Big>(any, is_const),
        _ => ptr_state::<ThrowingMove>(any, is_const),
    }
}

fn cast_value<T: AnyType + State>(
    x: &mut KiAny,
    op: &str,
    is_const: bool,
) -> Result<Value, AnyError> {
    match op {
        "cast_copy" => {
            let r = any_cast_copy::<T>(x)?;
            let state = r.state_json();
            r.destroy();
            Ok(state)
        }
        "cast_ref" if is_const => Ok(any_cast_ref::<T>(x)?.get()?.state_json()),
        "cast_ref" => Ok(any_cast_mut::<T>(x)?.get()?.state_json()),
        "cast_move" => {
            let r = any_cast_move::<T>(x)?;
            let state = r.state_json();
            r.destroy();
            Ok(state)
        }
        _ => Ok(any_cast_mut::<T>(x)?.get()?.state_json()),
    }
}

fn cast(type_: &str, x: &mut KiAny, op: &str, is_const: bool) -> Result<Value, AnyError> {
    match type_ {
        "int" => cast_value::<Int>(x, op, is_const),
        "double" => cast_value::<Double>(x, op, is_const),
        "vector" => cast_value::<Vector>(x, op, is_const),
        "SMALL" => cast_value::<Small>(x, op, is_const),
        "BIG" => cast_value::<Big>(x, op, is_const),
        _ => cast_value::<ThrowingMove>(x, op, is_const),
    }
}

/// The second module's `int`, `double` or `std::vector<int>` any for a "module" step.
fn module_any(type_: &str, args: &Value) -> Res<Result<KiAny, AnyError>> {
    if record_type(type_) {
        return Err("type has no module constructor".into());
    }
    Ok(match in_place_args(type_, args)? {
        Args::Int(v) => MODULE.in_place::<Int>(|| Ok(Int(v))),
        Args::Double(v) => MODULE.in_place::<Double>(|| Ok(Double(v))),
        Args::Vector(n, v) => MODULE.in_place::<Vector>(|| Ok(Vector(vec![v; n]))),
        Args::Rec(..) => return Err("type has no module constructor".into()),
    })
}

fn slot(v: &Value, n: i32) -> Res<usize> {
    Ok(usize::try_from(bounded(v, 0, n - 1)?).unwrap_or(0))
}

pub(crate) fn run_any(input: &Obj) -> Res<Value> {
    keys(input, &["op", "slots", "steps"])?;
    let n = bounded(&input["slots"], 1, MAX_SLOTS)?;
    let mut slots: Vec<Option<KiAny>> = (0..n).map(|_| None).collect();
    let log: Log = Rc::new(RefCell::new(Vec::new()));
    let mut results = Vec::new();
    let steps = list(&input["steps"])?;
    for raw in steps {
        let step = object(raw)?;
        let o = op(step)?;
        log.borrow_mut().clear();
        let result = run_step(step, o, n, &mut slots, &log)?;
        let events = std::mem::take(&mut *log.borrow_mut());
        results.push(json!({"r": result, "e": events}));
    }
    log.borrow_mut().clear();
    for s in slots.iter_mut() {
        *s = None;
    }
    let events = std::mem::take(&mut *log.borrow_mut());
    Ok(json!({"steps": results, "final": events}))
}

/// Install `make`'s object in `slots[s]` as `std::optional::emplace` does: the old any is
/// destroyed first; if the construction throws, the slot stays disengaged.
fn emplace_slot(
    slots: &mut [Option<KiAny>],
    s: usize,
    make: impl FnOnce() -> Result<KiAny, AnyError>,
) -> Res<Value> {
    if let Some(slot) = slots.get_mut(s) {
        *slot = None;
        match make() {
            Ok(a) => {
                *slot = Some(a);
                Ok(Value::Null)
            }
            Err(e) => thrown(e),
        }
    } else {
        Err("integer out of range".into())
    }
}

fn run_step(step: &Obj, o: &str, n: i32, slots: &mut [Option<KiAny>], log: &Log) -> Res<Value> {
    let engaged = |slots: &[Option<KiAny>], key: &str| -> Res<Option<usize>> {
        let s = slot(get(step, key)?, n)?;
        Ok(slots.get(s).and_then(Option::as_ref).map(|_| s))
    };
    match o {
        "default" => {
            keys(step, &["op", "slot"])?;
            let s = slot(&step["slot"], n)?;
            emplace_slot(slots, s, || Ok(KiAny::new()))
        }
        "copy_construct" | "move_construct" => {
            keys(step, &["op", "slot", "from"])?;
            let s = slot(&step["slot"], n)?;
            let from = slot(&step["from"], n)?;
            if s == from {
                return Err("slot aliases its source".into());
            }
            let Some(mut source) = slots.get_mut(from).and_then(Option::take) else {
                return Ok(Value::from(DISENGAGED));
            };
            let result = if o == "copy_construct" {
                emplace_slot(slots, s, || KiAny::copy_from(&source))
            } else {
                emplace_slot(slots, s, || KiAny::move_from(&mut source))
            };
            if let Some(f) = slots.get_mut(from) {
                *f = Some(source);
            }
            result
        }
        "value" => {
            keys(step, &["op", "slot", "type", "args", "rvalue"])?;
            let s = slot(&step["slot"], n)?;
            let type_ = read_type(&step["type"])?;
            let rvalue = boolean(&step["rvalue"])?;
            let local = make_local(local_args(type_, &step["args"])?, log);
            let mut out = Ok(Value::Null);
            let r = with_local(local, rvalue, &mut |make| {
                out = emplace_slot(slots, s, &mut *make);
                Ok(Value::Null)
            });
            guarded(r)?;
            out
        }
        "in_place" | "make_any" => {
            keys(step, &["op", "slot", "type", "args"])?;
            let s = slot(&step["slot"], n)?;
            let type_ = read_type(&step["type"])?;
            let args = in_place_args(type_, &step["args"])?;
            if o == "make_any" {
                // The temporary is made first, then the slot's emplace moves it in.
                match construct_any(o, &args, log) {
                    Ok(mut tmp) => emplace_slot(slots, s, || KiAny::move_from(&mut tmp)),
                    Err(e) => thrown(e),
                }
            } else {
                emplace_slot(slots, s, || construct_any(o, &args, log))
            }
        }
        "in_place_il" | "make_any_il" => {
            keys(step, &["op", "slot", "type", "args"])?;
            let s = slot(&step["slot"], n)?;
            let type_ = read_type(&step["type"])?;
            let args = list_args(type_, &step["args"])?;
            if o == "make_any_il" {
                match construct_any_il(o, &args, log) {
                    Ok(mut tmp) => emplace_slot(slots, s, || KiAny::move_from(&mut tmp)),
                    Err(e) => thrown(e),
                }
            } else {
                emplace_slot(slots, s, || construct_any_il(o, &args, log))
            }
        }
        "module" => {
            // The any is made by the second module, then moved into the slot.
            keys(step, &["op", "slot", "type", "args"])?;
            let s = slot(&step["slot"], n)?;
            let made = if string(&step["type"])? == "probe" {
                // The module's own anonymous-namespace Probe.
                let args = object(&step["args"])?;
                keys(args, &["value"])?;
                let v = int(&args["value"])?;
                MODULE.in_place::<ModuleProbe>(|| Ok(ModuleProbe(v)))
            } else {
                module_any(read_type(&step["type"])?, &step["args"])?
            };
            match made {
                Ok(mut tmp) => emplace_slot(slots, s, || KiAny::move_from(&mut tmp)),
                Err(e) => thrown(e),
            }
        }
        "destroy" => {
            keys(step, &["op", "slot"])?;
            let s = slot(&step["slot"], n)?;
            if let Some(slot) = slots.get_mut(s) {
                *slot = None;
            }
            Ok(Value::Null)
        }
        "copy_assign" | "move_assign" | "swap" | "swap_free" => {
            keys(step, &["op", "a", "b"])?;
            let a = engaged(slots, "a")?;
            let b = engaged(slots, "b")?;
            let (Some(a), Some(b)) = (a, b) else {
                return Ok(Value::from(DISENGAGED));
            };
            if a == b {
                let Some(x) = slots.get_mut(a).and_then(Option::as_mut) else {
                    return Ok(Value::from(DISENGAGED));
                };
                return guarded(match o {
                    "copy_assign" => x.copy_assign_self().map(|()| Value::Null),
                    "move_assign" => {
                        x.move_assign_self();
                        Ok(Value::Null)
                    }
                    _ => {
                        x.swap_self();
                        Ok(Value::Null)
                    }
                });
            }
            let (Some(mut x), Some(mut y)) = (
                slots.get_mut(a).and_then(Option::take),
                slots.get_mut(b).and_then(Option::take),
            ) else {
                return Ok(Value::from(DISENGAGED));
            };
            let r = match o {
                "copy_assign" => x.copy_assign(&y),
                "move_assign" => x.move_assign(&mut y),
                "swap" => x.swap(&mut y),
                _ => swap(&mut x, &mut y),
            };
            if let Some(sa) = slots.get_mut(a) {
                *sa = Some(x);
            }
            if let Some(sb) = slots.get_mut(b) {
                *sb = Some(y);
            }
            guarded(r.map(|()| Value::Null))
        }
        "same_manager" => {
            keys(step, &["op", "a", "b"])?;
            let a = engaged(slots, "a")?;
            let b = engaged(slots, "b")?;
            let (Some(x), Some(y)) = (
                a.and_then(|a| slots.get(a)).and_then(Option::as_ref),
                b.and_then(|b| slots.get(b)).and_then(Option::as_ref),
            ) else {
                return Ok(Value::from(DISENGAGED));
            };
            Ok(json!(x.manager() == y.manager()))
        }
        "assign_value" => {
            keys(step, &["op", "slot", "type", "args", "rvalue"])?;
            let s = engaged(slots, "slot")?;
            let type_ = read_type(&step["type"])?;
            let rvalue = boolean(&step["rvalue"])?;
            let Some(s) = s else {
                object(&step["args"])?;
                return Ok(Value::from(DISENGAGED));
            };
            let local = make_local(local_args(type_, &step["args"])?, log);
            let Some(x) = slots.get_mut(s).and_then(Option::as_mut) else {
                return Ok(Value::from(DISENGAGED));
            };
            guarded(with_local(local, rvalue, &mut |make| {
                let mut tmp = make()?;
                x.move_assign(&mut tmp)?;
                Ok(Value::Null)
            }))
        }
        "emplace" | "emplace_il" => {
            keys(step, &["op", "slot", "type", "args"])?;
            let s = engaged(slots, "slot")?;
            let type_ = read_type(&step["type"])?;
            let Some(s) = s else {
                object(&step["args"])?;
                return Ok(Value::from(DISENGAGED));
            };
            let Some(x) = slots.get_mut(s).and_then(Option::as_mut) else {
                return Ok(Value::from(DISENGAGED));
            };
            if o == "emplace" {
                let args = in_place_args(type_, &step["args"])?;
                guarded(emplace_state(x, &args, log))
            } else {
                let args = list_args(type_, &step["args"])?;
                guarded(emplace_il_state(x, &args, log))
            }
        }
        "reset" | "has_value" | "type" => {
            keys(step, &["op", "slot"])?;
            let Some(s) = engaged(slots, "slot")? else {
                return Ok(Value::from(DISENGAGED));
            };
            let Some(x) = slots.get_mut(s).and_then(Option::as_mut) else {
                return Ok(Value::from(DISENGAGED));
            };
            Ok(match o {
                "reset" => {
                    x.reset();
                    Value::Null
                }
                "has_value" => json!(x.has_value()),
                _ => {
                    let info = x.type_info();
                    json!({"name": info.name(), "hash": crate::hex_out(info.hash_code())})
                }
            })
        }
        "cast_ptr" => {
            keys(step, &["op", "slot", "target", "const"])?;
            let target = read_target(&step["target"])?;
            let is_const = boolean(&step["const"])?;
            if step["slot"].is_null() {
                return cast_ptr(target, None, is_const);
            }
            let Some(s) = engaged(slots, "slot")? else {
                return Ok(Value::from(DISENGAGED));
            };
            cast_ptr(target, slots.get_mut(s).and_then(Option::as_mut), is_const)
        }
        "cast_ref" | "cast_copy" => {
            keys(step, &["op", "slot", "type", "const"])?;
            let s = engaged(slots, "slot")?;
            let type_ = read_type(&step["type"])?;
            let is_const = boolean(&step["const"])?;
            let Some(x) = s.and_then(|s| slots.get_mut(s)).and_then(Option::as_mut) else {
                return Ok(Value::from(DISENGAGED));
            };
            guarded(cast(type_, x, o, is_const))
        }
        "cast_move" | "cast_rref" => {
            keys(step, &["op", "slot", "type"])?;
            let s = engaged(slots, "slot")?;
            let type_ = read_type(&step["type"])?;
            let Some(x) = s.and_then(|s| slots.get_mut(s)).and_then(Option::as_mut) else {
                return Ok(Value::from(DISENGAGED));
            };
            guarded(cast(type_, x, o, false))
        }
        _ => Err("unknown operation".into()),
    }
}
