//! The local interface's messages (`apps.md#the-local-interface`): each one
//! record in the base encoding, its fields numbered by the tables in
//! [`table`].
//!
//! The window holds what it sends and what it is told by the tables'
//! names, as the text rendering shows them (`{request: say, who: ...}`), so
//! that its code reads as the specification does: a [`Value`]. This module
//! turns one form into the other at the edge, by the tables. Bytes (a key,
//! an id, a hash) are bytes on the wire, and hex text here, which is how
//! the window keeps and compares them.

pub mod table;

use std::collections::BTreeMap;
use std::fmt;

use cardinal_encoding::{Int, Record, Value as Wire};
use serde::de::value::{MapDeserializer, SeqDeserializer};
use serde::de::{self, IntoDeserializer, Visitor};

pub use table::{Field, Page, Request, Ty};
use table::{ERROR_FIELDS, PROGRAM, REQUESTS};
#[cfg(test)]
use table::{EVENTS, FRAMES};

/// The largest message either side sends.
pub const MAX_MESSAGE: usize = 256 * 1024;

/// A reply's key 0 when the request was done, and the errors the window
/// tells apart (`apps.md`, Errors).
pub const OK: u64 = 0;
pub const MALFORMED: u64 = 2;
pub const UNKNOWN_REQUEST: u64 = 3;
/// The answer would be larger than a message: of a page whose next item is
/// too large on its own, the error says which, in `at` and `id`.
pub const TOO_LARGE: u64 = 4;
/// A guardian accepting an invitation made for someone they guard must say
/// whom, in `for`.
pub const NEEDS_FOR: u64 = 6;
/// A reply's key 1 in an error: why, in words.
const WHY: u64 = 1;

/// A request, a reply, or something in one, by the tables' names. A
/// request names itself in `cmd`.
#[derive(Clone, Debug, Default, PartialEq)]
pub enum Value {
    /// Not there: a field left out.
    #[default]
    Null,
    Bool(bool),
    Uint(u64),
    Int(i64),
    Text(String),
    /// Bytes on the wire, held as hex.
    Hex(String),
    List(Vec<Value>),
    Rec(BTreeMap<String, Value>),
}

static NULL: Value = Value::Null;

impl Value {
    /// Text, or bytes as hex.
    pub fn as_str(&self) -> Option<&str> {
        match self {
            Value::Text(s) | Value::Hex(s) => Some(s),
            _ => None,
        }
    }

    pub fn as_bool(&self) -> Option<bool> {
        match self {
            Value::Bool(b) => Some(*b),
            _ => None,
        }
    }

    pub fn as_u64(&self) -> Option<u64> {
        match self {
            Value::Uint(n) => Some(*n),
            Value::Int(n) => u64::try_from(*n).ok(),
            _ => None,
        }
    }

    pub fn as_array(&self) -> Option<&Vec<Value>> {
        match self {
            Value::List(v) => Some(v),
            _ => None,
        }
    }

    pub fn as_object(&self) -> Option<&BTreeMap<String, Value>> {
        match self {
            Value::Rec(m) => Some(m),
            _ => None,
        }
    }

    pub fn as_object_mut(&mut self) -> Option<&mut BTreeMap<String, Value>> {
        match self {
            Value::Rec(m) => Some(m),
            _ => None,
        }
    }

    pub fn is_null(&self) -> bool {
        matches!(self, Value::Null)
    }

    #[cfg(test)]
    pub fn is_object(&self) -> bool {
        matches!(self, Value::Rec(_))
    }

    pub fn is_string(&self) -> bool {
        matches!(self, Value::Text(_) | Value::Hex(_))
    }

    /// The field of a record of this name, if it is there.
    pub fn get(&self, name: &str) -> Option<&Value> {
        self.as_object()?.get(name).filter(|v| !v.is_null())
    }

    /// A record of the fields given; none at all is an empty one.
    pub fn rec() -> Value {
        Value::Rec(BTreeMap::new())
    }
}

/// An id the window holds as hex, as a reply gave it, to send as the bytes
/// it is: a ref the service need not look up by name. Bytes name that id
/// and nothing else (`apps.md`, Numbers), whole or as much of it as a reply
/// gives, so only an id the service handed out is given here, never a name
/// or the start of one; text that is no id's length in hex goes as text.
pub fn id(hex: &str) -> Value {
    Value::Hex(hex.to_owned())
}

/// The lengths, in bytes, of what a ref as bytes may be: the short form
/// of a person's or a device's id the service gives (8), a message's or an
/// invitation's id (16), and a person's, a device's, a group's or an
/// entry's (32).
const ID_LENGTHS: [usize; 3] = [8, 16, 32];

/// A ref the window holds as hex, as bytes when it is an id's length in
/// hex, and otherwise as the text it is: the service then reads it as a
/// person types it.
fn ref_to_wire(s: &str) -> Wire {
    match hex::decode(s) {
        Ok(b) if ID_LENGTHS.contains(&b.len()) => Wire::Bytes(b),
        _ => Wire::Text(s.to_owned()),
    }
}

impl std::ops::Index<&str> for Value {
    type Output = Value;
    fn index(&self, name: &str) -> &Value {
        self.as_object().and_then(|m| m.get(name)).unwrap_or(&NULL)
    }
}

impl std::ops::Index<usize> for Value {
    type Output = Value;
    fn index(&self, i: usize) -> &Value {
        self.as_array().and_then(|v| v.get(i)).unwrap_or(&NULL)
    }
}

/// Sets a field, making a record of what was nothing.
impl std::ops::IndexMut<&str> for Value {
    fn index_mut(&mut self, name: &str) -> &mut Value {
        if self.is_null() {
            *self = Value::rec();
        }
        match self {
            Value::Rec(m) => m.entry(name.to_owned()).or_default(),
            _ => panic!("{name} set on what is not a record"),
        }
    }
}

impl PartialEq<bool> for Value {
    fn eq(&self, b: &bool) -> bool {
        self.as_bool() == Some(*b)
    }
}

impl PartialEq<&str> for Value {
    fn eq(&self, s: &&str) -> bool {
        self.as_str() == Some(*s)
    }
}

impl PartialEq<str> for Value {
    fn eq(&self, s: &str) -> bool {
        self.as_str() == Some(s)
    }
}

impl PartialEq<String> for Value {
    fn eq(&self, s: &String) -> bool {
        self.as_str() == Some(s.as_str())
    }
}

impl PartialEq<u64> for Value {
    fn eq(&self, n: &u64) -> bool {
        self.as_u64() == Some(*n)
    }
}

impl From<bool> for Value {
    fn from(b: bool) -> Value {
        Value::Bool(b)
    }
}

macro_rules! from_uint {
    ($($t:ty),*) => {$(
        impl From<$t> for Value {
            fn from(n: $t) -> Value {
                Value::Uint(n as u64)
            }
        }
    )*};
}
from_uint!(u8, u16, u32, u64, usize);

impl From<i64> for Value {
    fn from(n: i64) -> Value {
        Value::Int(n)
    }
}

impl From<&str> for Value {
    fn from(s: &str) -> Value {
        Value::Text(s.to_owned())
    }
}

impl From<String> for Value {
    fn from(s: String) -> Value {
        Value::Text(s)
    }
}

impl From<&String> for Value {
    fn from(s: &String) -> Value {
        Value::Text(s.clone())
    }
}

impl From<&Value> for Value {
    fn from(v: &Value) -> Value {
        v.clone()
    }
}

impl<T: Into<Value>> From<Option<T>> for Value {
    fn from(v: Option<T>) -> Value {
        v.map_or(Value::Null, Into::into)
    }
}

impl<T: Into<Value>> From<Vec<T>> for Value {
    fn from(v: Vec<T>) -> Value {
        Value::List(v.into_iter().map(Into::into).collect())
    }
}

impl<T: Into<Value> + Clone> From<&[T]> for Value {
    fn from(v: &[T]) -> Value {
        Value::List(v.iter().cloned().map(Into::into).collect())
    }
}

impl<T: Into<Value>, const N: usize> From<[T; N]> for Value {
    fn from(v: [T; N]) -> Value {
        Value::List(v.into_iter().map(Into::into).collect())
    }
}

/// What makes a [`Value`] of itself without being used up, as `named!`
/// takes what it is given.
pub trait ToValue {
    fn to_value(&self) -> Value;
}

impl<T: ToValue + ?Sized> ToValue for &T {
    fn to_value(&self) -> Value {
        (**self).to_value()
    }
}

impl ToValue for Value {
    fn to_value(&self) -> Value {
        self.clone()
    }
}

impl ToValue for bool {
    fn to_value(&self) -> Value {
        Value::Bool(*self)
    }
}

macro_rules! to_uint {
    ($($t:ty),*) => {$(
        impl ToValue for $t {
            fn to_value(&self) -> Value {
                Value::Uint(*self as u64)
            }
        }
    )*};
}
to_uint!(u8, u16, u32, u64, usize);

impl ToValue for i64 {
    fn to_value(&self) -> Value {
        Value::Int(*self)
    }
}

/// A number as written, `2`: a count when it is not negative.
impl ToValue for i32 {
    fn to_value(&self) -> Value {
        match u64::try_from(*self) {
            Ok(n) => Value::Uint(n),
            Err(_) => Value::Int(i64::from(*self)),
        }
    }
}

impl ToValue for str {
    fn to_value(&self) -> Value {
        Value::Text(self.to_owned())
    }
}

impl ToValue for String {
    fn to_value(&self) -> Value {
        Value::Text(self.clone())
    }
}

/// A path on this device's disk, as text.
impl ToValue for std::path::Path {
    fn to_value(&self) -> Value {
        Value::Text(self.to_string_lossy().into_owned())
    }
}

impl ToValue for std::path::PathBuf {
    fn to_value(&self) -> Value {
        self.as_path().to_value()
    }
}

impl<T: ToValue> ToValue for Option<T> {
    fn to_value(&self) -> Value {
        self.as_ref().map_or(Value::Null, ToValue::to_value)
    }
}

impl<T: ToValue> ToValue for [T] {
    fn to_value(&self) -> Value {
        Value::List(self.iter().map(ToValue::to_value).collect())
    }
}

impl<T: ToValue> ToValue for Vec<T> {
    fn to_value(&self) -> Value {
        self.as_slice().to_value()
    }
}

impl<T: ToValue, const N: usize> ToValue for [T; N] {
    fn to_value(&self) -> Value {
        self.as_slice().to_value()
    }
}

/// A [`Value`] written as the text rendering writes one, with the tables'
/// names in quotes: `named!({"cmd": "say", "who": who, "text": text})`.
/// A value is any expression that makes one ([`ToValue`], which uses
/// nothing up), a list in brackets, a record in braces, or `null`.
#[macro_export]
macro_rules! named {
    (null) => { $crate::api::Value::Null };
    ({ $($body:tt)* }) => {{
        #[allow(unused_mut)]
        let mut m = ::std::collections::BTreeMap::<String, $crate::api::Value>::new();
        $crate::named!(@rec m ($($body)*));
        $crate::api::Value::Rec(m)
    }};
    ([ $($body:tt)* ]) => {{
        #[allow(unused_mut)]
        let mut v = ::std::vec::Vec::<$crate::api::Value>::new();
        $crate::named!(@list v () ($($body)*));
        $crate::api::Value::List(v)
    }};
    ($e:expr) => { $crate::api::ToValue::to_value(&$e) };

    (@rec $m:ident ()) => {};
    (@rec $m:ident ($k:literal : $($rest:tt)*)) => {
        $crate::named!(@field $m $k () ($($rest)*));
    };
    (@field $m:ident $k:literal ($($v:tt)*) (, $($rest:tt)*)) => {
        $m.insert(String::from($k), $crate::named!($($v)*));
        $crate::named!(@rec $m ($($rest)*));
    };
    (@field $m:ident $k:literal ($($v:tt)*) ()) => {
        $m.insert(String::from($k), $crate::named!($($v)*));
    };
    (@field $m:ident $k:literal ($($v:tt)*) ($t:tt $($rest:tt)*)) => {
        $crate::named!(@field $m $k ($($v)* $t) ($($rest)*));
    };

    (@list $v:ident () ()) => {};
    (@list $v:ident ($($x:tt)+) ()) => { $v.extend([$crate::named!($($x)+)]); };
    (@list $v:ident ($($x:tt)+) (, $($rest:tt)*)) => {
        $v.extend([$crate::named!($($x)+)]);
        $crate::named!(@list $v () ($($rest)*));
    };
    (@list $v:ident ($($x:tt)*) ($t:tt $($rest:tt)*)) => {
        $crate::named!(@list $v ($($x)* $t) ($($rest)*));
    };
}

/// What went wrong with a request: the reply's error and why, or why there
/// was no reply to read.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Refused {
    pub status: u64,
    pub why: String,
    /// Of error 4 to a page: the item too large for a message on its own,
    /// by its place as `after` counts.
    pub at: Option<u64>,
    /// And by its id, where its records have one.
    pub id: Option<Vec<u8>>,
}

impl Refused {
    /// An error with nothing said of an item.
    pub fn new(status: u64, why: impl Into<String>) -> Refused {
        Refused {
            status,
            why: why.into(),
            ..Refused::default()
        }
    }
}

impl fmt::Display for Refused {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.why)
    }
}

fn malformed(why: impl Into<String>) -> Refused {
    Refused::new(MALFORMED, why)
}

/// The request of this name, if the service answers it.
pub fn request(name: &str) -> Option<&'static Request> {
    REQUESTS.iter().find(|r| r.name == name && !r.gone)
}

/// The field of this name still in use: a name given again, when its type
/// had to change, names the new field, never the one no longer used.
fn field<'a>(fields: &'a [Field], name: &str) -> Option<&'a Field> {
    fields
        .iter()
        .find(|f| f.name == name && !matches!(f.ty, Ty::Gone(_)))
}

fn uint(n: u64, at: &str) -> Result<Wire, String> {
    Int::from_u64(n)
        .map(Wire::Int)
        .ok_or_else(|| format!("{at} is too large"))
}

fn int(n: i64, at: &str) -> Result<Wire, String> {
    Int::new(n)
        .map(Wire::Int)
        .ok_or_else(|| format!("{at} is too large"))
}

fn bytes(s: &str, at: &str) -> Result<Wire, String> {
    hex::decode(s)
        .map(Wire::Bytes)
        .map_err(|_| format!("{at} should be hex"))
}

/// A value the window holds by name, in its wire form.
fn to_wire(ty: &Ty, v: &Value, at: &str) -> Result<Wire, String> {
    let wrong = |what: &str| format!("{at} should be {what}, not {v:?}");
    Ok(match (ty, v) {
        (Ty::Text, Value::Text(s) | Value::Hex(s)) => Wire::Text(s.clone()),
        (Ty::Bytes, Value::Text(s) | Value::Hex(s)) => bytes(s, at)?,
        (Ty::Uint, Value::Uint(n)) => uint(*n, at)?,
        (Ty::Uint, Value::Int(n)) if *n >= 0 => uint(*n as u64, at)?,
        (Ty::Int | Ty::Scalar, Value::Int(n)) => int(*n, at)?,
        (Ty::Int | Ty::Scalar, Value::Uint(n)) => uint(*n, at)?,
        (Ty::Bool, Value::Bool(b)) => Wire::Int(Int::from(*b)),
        // An id goes as its bytes; what a person typed, as text.
        (Ty::Ref, Value::Hex(s)) => ref_to_wire(s),
        (Ty::Ref, Value::Text(s)) => Wire::Text(s.clone()),
        (Ty::Kind, Value::Uint(n)) => uint(*n, at)?,
        (Ty::Kind, Value::Text(s) | Value::Hex(s)) => bytes(s, at)?,
        (Ty::Scalar, Value::Text(s)) => Wire::Text(s.clone()),
        (Ty::List(item), Value::List(xs)) => {
            let mut out = Vec::with_capacity(xs.len());
            for (i, x) in xs.iter().enumerate() {
                out.push(to_wire(item, x, &format!("{at}[{i}]"))?);
            }
            Wire::List(out)
        }
        (Ty::Rec(r), Value::Rec(m)) => Wire::Record(record_to_wire(r.fields, m, at)?),
        (Ty::Recs(r), Value::List(xs)) => {
            let mut out = Vec::with_capacity(xs.len());
            for (i, x) in xs.iter().enumerate() {
                let at = format!("{at}[{i}]");
                let m = x
                    .as_object()
                    .ok_or_else(|| format!("{at} should be a record"))?;
                out.push(Wire::Record(record_to_wire(r.fields, m, &at)?));
            }
            Wire::List(out)
        }
        (Ty::Gone(_), _) => return Err(format!("{at} is no longer used")),
        (Ty::Text, _) | (Ty::Ref, _) => return Err(wrong("text")),
        (Ty::Bytes, _) => return Err(wrong("hex")),
        (Ty::Bool, _) => return Err(wrong("true or false")),
        (Ty::List(_) | Ty::Recs(_), _) => return Err(wrong("a list")),
        (Ty::Rec(_), _) => return Err(wrong("a record")),
        _ => return Err(wrong("a number")),
    })
}

fn record_to_wire(
    fields: &[Field],
    m: &BTreeMap<String, Value>,
    at: &str,
) -> Result<Record, String> {
    let mut r = Record::new();
    for (k, v) in m {
        if v.is_null() {
            continue;
        }
        let f = field(fields, k).ok_or_else(|| format!("{at} has no field {k}"))?;
        r.insert(f.n, to_wire(&f.ty, v, &format!("{at}.{k}"))?);
    }
    Ok(r)
}

/// A value off the wire, by name.
fn from_wire(ty: &Ty, v: &Wire, at: &str) -> Result<Value, String> {
    let wrong = |what: &str| format!("{at} should be {what}, not {v}");
    Ok(match (ty, v) {
        (Ty::Text, Wire::Text(s)) => Value::Text(s.clone()),
        (Ty::Bytes, Wire::Bytes(b)) => Value::Hex(hex::encode(b)),
        (Ty::Uint, Wire::Int(i)) => Value::Uint(i.as_u64().ok_or_else(|| wrong("not negative"))?),
        (Ty::Int, Wire::Int(i)) => Value::Int(i.get()),
        (Ty::Bool, _) => Value::Bool(v.as_bool().ok_or_else(|| wrong("0 or 1"))?),
        (Ty::Ref | Ty::Kind, Wire::Bytes(b)) => Value::Hex(hex::encode(b)),
        (Ty::Ref | Ty::Scalar, Wire::Text(s)) => Value::Text(s.clone()),
        (Ty::Kind, Wire::Int(i)) => Value::Uint(i.as_u64().ok_or_else(|| wrong("not negative"))?),
        (Ty::Scalar, Wire::Int(i)) => Value::Int(i.get()),
        (Ty::List(item), Wire::List(xs)) => {
            let mut out = Vec::with_capacity(xs.len());
            for (i, x) in xs.iter().enumerate() {
                out.push(from_wire(item, x, &format!("{at}[{i}]"))?);
            }
            Value::List(out)
        }
        (Ty::Rec(r), Wire::Record(rec)) => Value::Rec(record_from_wire(r.fields, rec, at, 1)?),
        (Ty::Recs(r), Wire::List(xs)) => {
            let mut out = Vec::with_capacity(xs.len());
            for (i, x) in xs.iter().enumerate() {
                let at = format!("{at}[{i}]");
                let rec = x
                    .as_record()
                    .ok_or_else(|| format!("{at} should be a record"))?;
                out.push(Value::Rec(record_from_wire(r.fields, rec, &at, 1)?));
            }
            Value::List(out)
        }
        (Ty::Gone(_), _) => Value::Null,
        _ => return Err(wrong("of another type")),
    })
}

/// The fields of `rec` the table names, from key `first` up. What a later
/// service added is left out, and what is no longer used.
fn record_from_wire(
    fields: &[Field],
    rec: &Record,
    at: &str,
    first: u64,
) -> Result<BTreeMap<String, Value>, String> {
    let mut m = BTreeMap::new();
    for (k, v) in rec.iter() {
        if *k < first {
            continue;
        }
        let Some(f) = fields.iter().find(|f| f.n == *k) else {
            continue;
        };
        if matches!(f.ty, Ty::Gone(_)) {
            continue;
        }
        m.insert(
            f.name.to_owned(),
            from_wire(&f.ty, v, &format!("{at}.{}", f.name))?,
        );
    }
    Ok(m)
}

/// A request as a message: `req` names it in `cmd`, its arguments by name.
pub fn encode_request(req: &Value) -> Result<(&'static Request, Vec<u8>), Refused> {
    let m = req
        .as_object()
        .ok_or_else(|| malformed("a request is a record"))?;
    let name = req["cmd"].as_str().unwrap_or("");
    let spec = request(name)
        .ok_or_else(|| Refused::new(UNKNOWN_REQUEST, format!("there is no request {name:?}")))?;
    let mut args = m.clone();
    args.remove("cmd");
    let mut r = record_to_wire(spec.args, &args, name).map_err(malformed)?;
    r.insert(0, spec.n);
    Ok((spec, r.encode()))
}

/// An error reply to the request `name`, whose status is `status`: why, and
/// which item, of error 4 to a page, as the way by name reads it (the typed
/// way reads it with the crate, strictly: `service::refusal`).
fn refusal(name: &str, status: u64, r: &Record) -> Refused {
    let why = r.get(WHY).and_then(Wire::as_text).unwrap_or("");
    let why = if why.is_empty() {
        format!("the service refused {name} ({status})")
    } else {
        why.to_owned()
    };
    // What an error says besides why: which item, of error 4 to a page.
    let said = record_from_wire(ERROR_FIELDS, r, "error", 2).unwrap_or_default();
    Refused {
        status,
        why,
        at: said.get("at").and_then(Value::as_u64),
        id: said
            .get("id")
            .and_then(Value::as_str)
            .and_then(|h| hex::decode(h).ok()),
    }
}

/// A reply off the wire: its fields by name, or its error and why.
pub fn decode_reply(spec: &Request, msg: &[u8]) -> Result<Value, Refused> {
    let r = Record::decode(msg).map_err(|e| malformed(format!("not one record: {e}")))?;
    let status = r
        .get(0)
        .and_then(Wire::as_uint)
        .ok_or_else(|| malformed("a reply's key 0 is its status"))?;
    if status != OK {
        return Err(refusal(spec.name, status, &r));
    }
    record_from_wire(spec.reply, &r, spec.name, 2)
        .map(Value::Rec)
        .map_err(malformed)
}

/// What the service's program wrote when asked `option` (`--store`,
/// `--clear`; `apps.md`, What the program says): one record, numbered as a
/// reply is, its fields by name.
pub fn decode_program(option: &str, msg: &[u8]) -> Result<Value, Refused> {
    let spec = PROGRAM
        .iter()
        .find(|r| r.name == option)
        .ok_or_else(|| malformed(format!("the program is not asked {option}")))?;
    decode_reply(spec, msg)
}

/// A `watch` event off the wire: the count of changes, for an event that
/// something changed; `None` for one this window does not know.
#[cfg(test)]
pub fn decode_event(msg: &[u8]) -> Result<Option<u64>, Refused> {
    let r = Record::decode(msg).map_err(|e| malformed(format!("not one record: {e}")))?;
    let changed = &EVENTS[0];
    if r.get(0).and_then(Wire::as_uint) != Some(changed.n) {
        return Ok(None);
    }
    let seq = field(changed.args, "seq").and_then(|f| r.get(f.n));
    Ok(Some(seq.and_then(Wire::as_uint).unwrap_or(0)))
}

/// A frame of a call's media, either way, by name: the window's old way,
/// kept where the tests show the typed frames say the same
/// (`records::tests`). The window reads and writes the interface's own
/// frame records (`records::read_frame`, `Streamed::message`).
#[cfg(test)]
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Frame {
    /// Audio, in the codec this window chose; in a group call, `from`
    /// says whose voice it is.
    Audio {
        audio: Vec<u8>,
        from: Option<Vec<u8>>,
    },
    /// A frame of another format the call took, by its 32-byte name; in a
    /// group, a picture with its `size`, 1 small or 2 large
    /// (`basics/video.md#groups`).
    Other {
        frame: Vec<u8>,
        format: Vec<u8>,
        from: Option<Vec<u8>>,
        size: Option<u64>,
    },
    /// The shape of the area a receiver shows video in
    /// (`basics/video.md#viewports`): this window's own, going out, or a
    /// receiver's, coming in.
    Viewport {
        width: u64,
        height: u64,
        from: Option<Vec<u8>>,
    },
    /// In a group, the level this window asks of the sender `from`: 0 none,
    /// 1 small, 2 large, a ceiling the service may not reach.
    Level { level: u64, from: Vec<u8> },
    /// In a group, which sizes of this window's own pictures are asked for.
    Asked { small: bool, large: bool },
    /// A key picture of `size`: going out, asked of the sender `from`;
    /// coming in, without `from`, asked of this window's own.
    Key { from: Option<Vec<u8>>, size: u64 },
    /// Whether this person's camera is on, from the window: when the
    /// call's connection opens and as it changes (`basics/video.md#cameras`).
    Camera { on: bool },
}

#[cfg(test)]
fn frame_kind(name: &str) -> &'static Request {
    FRAMES
        .iter()
        .find(|f| f.name == name)
        .expect("the table has it")
}

#[cfg(test)]
fn frame_field(kind: &Request, name: &str) -> u64 {
    field(kind.args, name).expect("the table has it").n
}

/// A frame as a message.
#[cfg(test)]
pub fn frame_message(f: &Frame) -> Vec<u8> {
    let (kind, fields): (_, Vec<(&str, &[u8])>) = match f {
        Frame::Audio { audio, from } => {
            let mut v = vec![("audio", &audio[..])];
            v.extend(from.as_deref().map(|b| ("from", b)));
            (frame_kind("audio"), v)
        }
        Frame::Other {
            frame,
            format,
            from,
            size,
        } => {
            let kind = frame_kind("frame");
            let mut r = Record::new()
                .with(0, kind.n)
                .with(frame_field(kind, "frame"), frame.clone())
                .with(frame_field(kind, "format"), format.clone());
            if let Some(from) = from {
                r.insert(frame_field(kind, "from"), from.clone());
            }
            if let Some(size) = size {
                r.insert(frame_field(kind, "size"), *size);
            }
            return r.encode();
        }
        Frame::Level { level, from } => {
            let kind = frame_kind("level");
            return Record::new()
                .with(0, kind.n)
                .with(frame_field(kind, "level"), *level)
                .with(frame_field(kind, "from"), from.clone())
                .encode();
        }
        Frame::Asked { small, large } => {
            let kind = frame_kind("asked");
            return Record::new()
                .with(0, kind.n)
                .with(frame_field(kind, "small"), u64::from(*small))
                .with(frame_field(kind, "large"), u64::from(*large))
                .encode();
        }
        Frame::Key { from, size } => {
            let kind = frame_kind("key");
            let mut r = Record::new()
                .with(0, kind.n)
                .with(frame_field(kind, "size"), *size);
            if let Some(from) = from {
                r.insert(frame_field(kind, "from"), from.clone());
            }
            return r.encode();
        }
        Frame::Camera { on } => {
            let kind = frame_kind("camera");
            return Record::new()
                .with(0, kind.n)
                .with(frame_field(kind, "camera"), u64::from(*on))
                .encode();
        }
        Frame::Viewport {
            width,
            height,
            from,
        } => {
            let kind = frame_kind("viewport");
            let mut r = Record::new()
                .with(0, kind.n)
                .with(frame_field(kind, "width"), *width)
                .with(frame_field(kind, "height"), *height);
            if let Some(from) = from {
                r.insert(frame_field(kind, "from"), from.clone());
            }
            return r.encode();
        }
    };
    let mut r = Record::new().with(0, kind.n);
    for (name, b) in fields {
        r.insert(frame_field(kind, name), b.to_vec());
    }
    r.encode()
}

/// A frame off the wire; `None` for one this window does not know, or
/// that is not one.
#[cfg(test)]
pub fn read_frame(msg: &[u8]) -> Option<Frame> {
    let r = Record::decode(msg).ok()?;
    let n = r.get(0)?.as_uint()?;
    let kind = FRAMES.iter().find(|f| f.n == n)?;
    // A field this kind of frame has, if the frame holds it.
    let at = |name: &str| field(kind.args, name).and_then(|f| r.get(f.n));
    let get = |name: &str| at(name).and_then(Wire::as_bytes);
    let from = get("from").map(<[u8]>::to_vec);
    let uint = |name: &str| at(name).and_then(Wire::as_uint);
    let flag = |name: &str| at(name).and_then(Wire::as_bool).unwrap_or(false);
    match kind.name {
        "audio" => Some(Frame::Audio {
            audio: get("audio")?.to_vec(),
            from,
        }),
        "frame" => Some(Frame::Other {
            frame: get("frame")?.to_vec(),
            format: get("format")?.to_vec(),
            from,
            size: uint("size"),
        }),
        "level" => Some(Frame::Level {
            level: uint("level")?,
            from: from?,
        }),
        "asked" => Some(Frame::Asked {
            small: flag("small"),
            large: flag("large"),
        }),
        "key" => Some(Frame::Key {
            from,
            size: uint("size")?,
        }),
        "camera" => Some(Frame::Camera {
            on: at("camera").and_then(Wire::as_bool)?,
        }),
        "viewport" => {
            let side = |name: &str| {
                r.get(frame_field(kind, name))
                    .and_then(Wire::as_uint)
                    .filter(|n| (1..=u64::from(u16::MAX)).contains(n))
            };
            Some(Frame::Viewport {
                width: side("width")?,
                height: side("height")?,
                from,
            })
        }
        _ => None,
    }
}

/// The lists of a paged reply, in the order of their numbers: what each
/// page gives some of (`apps.md`, Pages).
pub fn paged_lists(spec: &Request) -> Vec<&'static str> {
    let mut lists: Vec<&Field> = match spec.page {
        Page::Whole => Vec::new(),
        Page::Before { list } => spec.reply.iter().filter(|f| f.name == list).collect(),
        Page::After => spec
            .reply
            .iter()
            .filter(|f| matches!(f.ty, Ty::List(_) | Ty::Recs(_)))
            .collect(),
    };
    lists.sort_by_key(|f| f.n);
    lists.into_iter().map(|f| f.name).collect()
}

// ---- What the service says, as the window's own types ----

/// The error of reading a [`Value`] as a type of the window's.
pub type Error = de::value::Error;

/// Reads what the service said as one of the window's types, by its
/// fields' names.
pub fn from_value<T: de::DeserializeOwned>(v: Value) -> Result<T, Error> {
    T::deserialize(v)
}

impl<'de> IntoDeserializer<'de, Error> for Value {
    type Deserializer = Value;
    fn into_deserializer(self) -> Value {
        self
    }
}

impl<'de> de::Deserializer<'de> for Value {
    type Error = Error;

    fn deserialize_any<V: Visitor<'de>>(self, visitor: V) -> Result<V::Value, Error> {
        match self {
            Value::Null => visitor.visit_unit(),
            Value::Bool(b) => visitor.visit_bool(b),
            Value::Uint(n) => visitor.visit_u64(n),
            Value::Int(n) => visitor.visit_i64(n),
            Value::Text(s) | Value::Hex(s) => visitor.visit_string(s),
            Value::List(xs) => {
                let mut d = SeqDeserializer::new(xs.into_iter());
                let v = visitor.visit_seq(&mut d)?;
                d.end()?;
                Ok(v)
            }
            Value::Rec(m) => {
                let mut d = MapDeserializer::new(m.into_iter());
                let v = visitor.visit_map(&mut d)?;
                d.end()?;
                Ok(v)
            }
        }
    }

    fn deserialize_option<V: Visitor<'de>>(self, visitor: V) -> Result<V::Value, Error> {
        match self {
            Value::Null => visitor.visit_none(),
            v => visitor.visit_some(v),
        }
    }

    fn deserialize_newtype_struct<V: Visitor<'de>>(
        self,
        _name: &'static str,
        visitor: V,
    ) -> Result<V::Value, Error> {
        visitor.visit_newtype_struct(self)
    }

    fn deserialize_enum<V: Visitor<'de>>(
        self,
        _name: &'static str,
        _variants: &'static [&'static str],
        visitor: V,
    ) -> Result<V::Value, Error> {
        match self {
            Value::Text(s) | Value::Hex(s) => visitor.visit_enum(s.into_deserializer()),
            other => Err(de::Error::custom(format!("{other:?} is not one of a few"))),
        }
    }

    serde::forward_to_deserialize_any! {
        bool i8 i16 i32 i64 i128 u8 u16 u32 u64 u128 f32 f64 char str string
        bytes byte_buf unit unit_struct seq tuple tuple_struct map struct
        identifier ignored_any
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_request_goes_by_its_numbers_and_an_id_as_its_bytes() {
        // A person's id as `conversations` gives it: its first eight bytes.
        let sam = "abcdef0123456789";
        let req = named!({"cmd": "say", "who": id(sam), "text": "hi", "attach": ["/a"]});
        let (spec, msg) = encode_request(&req).unwrap();
        assert_eq!(spec.name, "say");
        let r = Record::decode(&msg).unwrap();
        assert_eq!(
            r.to_string(),
            r#"{0: 35, 1: h'abcdef0123456789', 2: "hi", 4: ["/a"]}"#
        );
        // Bytes name an id and nothing else: hex of no id's length is no id
        // the service gave, and goes as the text it is.
        for not in ["abcd", "abcdef01234567", "0123456789abcdef01"] {
            let req = named!({"cmd": "say", "who": id(not), "text": "hi"});
            let r = Record::decode(&encode_request(&req).unwrap().1).unwrap();
            assert_eq!(r.to_string(), format!(r#"{{0: 35, 1: "{not}", 2: "hi"}}"#));
        }
        let whole = "ab".repeat(32);
        let req = named!({"cmd": "group-leave", "group": id(&whole)});
        let r = Record::decode(&encode_request(&req).unwrap().1).unwrap();
        assert_eq!(r.get(1), Some(&Wire::Bytes(vec![0xab; 32])));
        // A name a person typed goes as text, and nothing left out is sent.
        let req = named!({"cmd": "say", "who": "Ana", "text": "hi", "reply_to": null});
        let r = Record::decode(&encode_request(&req).unwrap().1).unwrap();
        assert_eq!(r.to_string(), r#"{0: 35, 1: "Ana", 2: "hi"}"#);
    }

    /// A field whose type had to change keeps its number, no longer used,
    /// and its name names the new one: a host's key is bytes, in 4.
    #[test]
    fn a_name_given_again_names_the_field_in_use() {
        let key = "5b".repeat(32);
        let req = named!({"cmd": "restore-from-host", "words": "w", "at": "x:1",
                          "key": Value::Hex(key.clone())});
        let r = Record::decode(&encode_request(&req).unwrap().1).unwrap();
        assert_eq!(r.get(4), Some(&Wire::Bytes(vec![0x5b; 32])));
        assert_eq!(r.get(3), None, "the text key is no longer used");
        let host = Record::new()
            .with(2, "old sheet text")
            .with(3, "Attic")
            .with(4, vec![0x5b; 32]);
        let msg = Record::new()
            .with(0, 0u64)
            .with(2, vec![Wire::Record(host)])
            .encode();
        let v = decode_reply(request("recovery-sheet").unwrap(), &msg).unwrap();
        assert_eq!(v["hosts"][0]["key"], Value::Hex(key));
        assert_eq!(v["hosts"][0]["name"], "Attic");
    }

    /// Error 4 to a page says which item was too large on its own.
    #[test]
    fn an_error_says_which_item_was_too_large() {
        let msg = Record::new()
            .with(0, TOO_LARGE)
            .with(1, "that message is too large to send")
            .with(2, 7u64)
            .with(3, vec![9u8; 16])
            .encode();
        let r = decode_reply(request("messages").unwrap(), &msg).unwrap_err();
        assert_eq!(r.status, TOO_LARGE);
        assert_eq!(r.at, Some(7));
        assert_eq!(r.id.as_deref(), Some(&[9u8; 16][..]));
        // Any other error says nothing of an item.
        let msg = Record::new().with(0, 1u64).with(1, "no").encode();
        let r = decode_reply(request("messages").unwrap(), &msg).unwrap_err();
        assert_eq!((r.at, r.id), (None, None));
    }

    /// What the program says, asked `--store`, is one record numbered as a
    /// reply is.
    #[test]
    fn the_programs_record_is_read_by_its_table() {
        let holds = Record::new().with(2, true).with(5, 12u64).with(7, 2u64);
        let msg = Record::new()
            .with(0, 0u64)
            .with(2, holds)
            .with(4, "other")
            .with(5, "later")
            .encode();
        let v = decode_program("--store", &msg).unwrap();
        assert_eq!(v["store"], "other");
        assert_eq!(v["written_by"], "later");
        assert_eq!(v["holds"]["identity"], true);
        assert_eq!(v["holds"]["objects"], 12);
        assert!(decode_program("--store", b"{\"store\": \"other\"}\n").is_err());
        assert!(decode_program("--clear", &Record::new().with(0, 0u64).encode()).is_ok());
    }

    #[test]
    fn a_field_with_no_number_is_this_windows_mistake() {
        let req = named!({"cmd": "say", "whom": "Ana"});
        assert_eq!(encode_request(&req).unwrap_err().status, MALFORMED);
        let req = named!({"cmd": "recover-keep-succession", "id": "x"});
        assert_eq!(encode_request(&req).unwrap_err().status, UNKNOWN_REQUEST);
    }

    #[test]
    fn a_reply_is_read_by_name_with_bytes_as_hex() {
        let spec = request("conversations").unwrap();
        let person = Record::new()
            .with(2, vec![0xab, 0xcd])
            .with(5, "Sam")
            .with(12, true)
            .with(4, Record::new().with(2, false).with(3, "hi").with(4, 7u64))
            .with(99, "from a later service");
        let msg = Record::new()
            .with(0, 0u64)
            .with(2, vec![Wire::Record(person)])
            .with(3, false)
            .encode();
        let v = decode_reply(spec, &msg).unwrap();
        let c = &v["conversations"][0];
        assert_eq!(c["id"], "abcd");
        assert_eq!(c["name"], "Sam");
        assert_eq!(c["trusted"], true);
        assert_eq!(c["last"]["time"], 7);
        assert!(c["later"].is_null() && c.get("99").is_none());
        assert_eq!(v["more"], false);
    }

    #[test]
    fn an_error_says_its_number_and_why() {
        let spec = request("say").unwrap();
        let msg = Record::new()
            .with(0, 1u64)
            .with(1, "Ana is not listed")
            .encode();
        assert_eq!(
            decode_reply(spec, &msg),
            Err(Refused::new(1, "Ana is not listed"))
        );
    }

    #[test]
    fn what_was_said_is_read_as_the_windows_own_types() {
        #[derive(serde::Deserialize, Debug, PartialEq, Default)]
        #[serde(default)]
        struct Person {
            id: String,
            name: String,
            unread: u64,
            picture: Option<String>,
            members: Vec<String>,
        }
        let v = named!({"id": Value::Hex("ab".into()), "name": "Sam", "unread": 2u64,
                        "members": ["Bo", "Cy"]});
        let p: Person = from_value(v).unwrap();
        assert_eq!(
            p,
            Person {
                id: "ab".into(),
                name: "Sam".into(),
                unread: 2,
                picture: None,
                members: vec!["Bo".into(), "Cy".into()],
            }
        );
    }

    #[test]
    fn frames_go_both_ways_by_the_table() {
        let f = Frame::Other {
            frame: vec![1, 2],
            format: vec![9; 32],
            from: Some(vec![7]),
            size: None,
        };
        assert_eq!(read_frame(&frame_message(&f)), Some(f));
        // In a group a picture has a size; levels, asks and keys go by the
        // table too (`basics/video.md#groups`).
        let picture = Frame::Other {
            frame: vec![0x80, 1],
            format: vec![9; 32],
            from: None,
            size: Some(2),
        };
        let msg = frame_message(&picture);
        assert_eq!(
            Record::decode(&msg).unwrap().to_string(),
            format!("{{0: 2, 1: h'8001', 2: h'{}', 4: 2}}", "09".repeat(32))
        );
        assert_eq!(read_frame(&msg), Some(picture));
        let level = Frame::Level {
            level: 1,
            from: vec![3; 8],
        };
        let msg = frame_message(&level);
        assert_eq!(
            Record::decode(&msg).unwrap().to_string(),
            "{0: 4, 1: 1, 3: h'0303030303030303'}"
        );
        assert_eq!(read_frame(&msg), Some(level));
        let asked = Record::new().with(0, 5u64).with(1, 1u64).with(2, 0u64);
        assert_eq!(
            read_frame(&asked.encode()),
            Some(Frame::Asked {
                small: true,
                large: false
            })
        );
        let key = Frame::Key {
            from: Some(vec![3; 8]),
            size: 1,
        };
        assert_eq!(read_frame(&frame_message(&key)), Some(key));
        // Whether this person's camera is on: frame 7, a boolean.
        for on in [true, false] {
            let camera = Frame::Camera { on };
            let msg = frame_message(&camera);
            assert_eq!(
                Record::decode(&msg).unwrap().to_string(),
                format!("{{0: 7, 1: {}}}", u8::from(on))
            );
            assert_eq!(read_frame(&msg), Some(camera));
        }
        let theirs = Record::new().with(0, 6u64).with(4, 2u64);
        assert_eq!(
            read_frame(&theirs.encode()),
            Some(Frame::Key {
                from: None,
                size: 2
            })
        );
        let a = Frame::Audio {
            audio: vec![0, 0, 0, 1, 5],
            from: None,
        };
        let msg = frame_message(&a);
        assert_eq!(
            Record::decode(&msg).unwrap().to_string(),
            "{0: 1, 1: h'0000000105'}"
        );
        assert_eq!(read_frame(&msg), Some(a));
        let v = Frame::Viewport {
            width: 9,
            height: 16,
            from: None,
        };
        let msg = frame_message(&v);
        assert_eq!(
            Record::decode(&msg).unwrap().to_string(),
            "{0: 3, 1: 9, 2: 16}"
        );
        assert_eq!(read_frame(&msg), Some(v));
        let from = Frame::Viewport {
            width: 16,
            height: 9,
            from: Some(vec![1; 8]),
        };
        assert_eq!(read_frame(&frame_message(&from)), Some(from));
        // A side of nothing, or too big to be one, is no viewport.
        let zero = Record::new().with(0, 3u64).with(1, 0u64).with(2, 9u64);
        assert_eq!(read_frame(&zero.encode()), None);
        let big = Record::new().with(0, 3u64).with(1, 70_000u64).with(2, 9u64);
        assert_eq!(read_frame(&big.encode()), None);
        let changed = Record::new().with(0, 1u64).with(1, 4u64).encode();
        assert_eq!(decode_event(&changed), Ok(Some(4)));
    }

    #[test]
    fn a_page_is_cut_from_the_lists_in_turn() {
        assert_eq!(
            paged_lists(request("groups").unwrap()),
            ["groups", "offers", "rejoin"]
        );
        assert_eq!(paged_lists(request("messages").unwrap()), ["messages"]);
        assert!(paged_lists(request("say").unwrap()).is_empty());
    }
}
