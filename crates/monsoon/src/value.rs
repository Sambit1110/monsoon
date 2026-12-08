//! Values a Monsoon program works with, and how numbers are shown and compared.

use std::cell::{Ref, RefCell};
use std::collections::HashMap;

use crate::engine::{GroupId, ShapeKind, ThingId};
use crate::ops::MAX_TEXT_BYTES;
use std::rc::Rc;

#[derive(Clone, Debug)]
pub enum Value {
    Number(f64),
    Text(Rc<str>),
    Bool(bool),
    List(List),
    /// A shape made in a game.
    Thing(Thing),
    /// A legend group in a game: every thing of one kind in the map.
    Group(Group),
}

/// Same kind and same contents; two lists are equal only when they are the same list.
impl PartialEq for Value {
    fn eq(&self, other: &Value) -> bool {
        match (self, other) {
            (Value::Number(a), Value::Number(b)) => a == b,
            (Value::Text(a), Value::Text(b)) => a == b,
            (Value::Bool(a), Value::Bool(b)) => a == b,
            (Value::List(a), Value::List(b)) => a.ptr_eq(b),
            (Value::Thing(a), Value::Thing(b)) => a == b,
            (Value::Group(a), Value::Group(b)) => a == b,
            _ => false,
        }
    }
}

/// A legend group. Two groups are the same when their ids are.
#[derive(Debug, Clone)]
pub struct Group {
    pub id: GroupId,
    /// The name as written, with `_`.
    pub name: Rc<str>,
}

impl PartialEq for Group {
    fn eq(&self, other: &Group) -> bool {
        self.id == other.id
    }
}

impl Group {
    /// How the group shows as text.
    pub fn label(&self) -> String {
        format!("the {} group", self.name.replace('_', " "))
    }
}

/// A shape in a game: which one it is, and what kind.
#[derive(Debug, Clone, PartialEq)]
pub struct Thing {
    pub id: ThingId,
    pub kind: ShapeKind,
    /// How it shows as text, for a thing made from a group.
    pub label: Option<Rc<str>>,
}

impl Thing {
    /// How the thing shows as text.
    pub fn shown(&self) -> String {
        match &self.label {
            Some(l) => l.to_string(),
            None => format!("a {}", self.kind.name()),
        }
    }
}

/// A shared, editable list. Clones point at the same items.
#[derive(Clone, Debug)]
pub struct List(Rc<RefCell<Vec<Value>>>);

impl List {
    pub fn new(items: Vec<Value>) -> List {
        List(Rc::new(RefCell::new(items)))
    }

    pub fn ptr_eq(&self, other: &List) -> bool {
        Rc::ptr_eq(&self.0, &other.0)
    }

    /// An identity for this list, the same for every clone of it.
    pub fn addr(&self) -> usize {
        Rc::as_ptr(&self.0) as usize
    }

    pub fn items(&self) -> Ref<'_, Vec<Value>> {
        self.0.borrow()
    }

    pub fn push(&self, value: Value) {
        self.0.borrow_mut().push(value);
    }

    /// Removes and returns the item at `index`, or `None` when there is no such item.
    pub fn remove_at(&self, index: usize) -> Option<Value> {
        let mut items = self.0.borrow_mut();
        (index < items.len()).then(|| items.remove(index))
    }
}

impl Drop for List {
    /// Drains nested lists with a work list so a very deep list cannot overflow the stack.
    fn drop(&mut self) {
        if Rc::strong_count(&self.0) != 1 {
            return;
        }
        let Ok(mut own) = self.0.try_borrow_mut() else {
            return;
        };
        let mut work: Vec<Value> = std::mem::take(&mut *own);
        drop(own);
        while let Some(value) = work.pop() {
            if let Value::List(list) = value
                && Rc::strong_count(&list.0) == 1
                && let Ok(mut items) = list.0.try_borrow_mut()
            {
                work.append(&mut items);
            }
            // `list` drops here with no items left, so its own Drop does nothing deep.
        }
    }
}

const MAX_SAFE_INTEGER: f64 = 9007199254740991.0;
const SIGNIFICANT: usize = 10;

/// Splits Rust's `{:e}` output ("d.ddde-x") into its digits and decimal exponent.
fn split_scientific(s: &str) -> (Vec<u8>, i32) {
    let (mantissa, exp) = s.split_once('e').unwrap_or((s, "0"));
    let digits = mantissa
        .bytes()
        .filter(u8::is_ascii_digit)
        .map(|b| b - b'0')
        .collect();
    (digits, exp.parse().unwrap_or(0))
}

/// Rounds to 10 significant digits, half away from zero (on the magnitude).
/// Returns exactly 10 digits and the exponent of the first one.
fn round_significant(mut digits: Vec<u8>, mut exp: i32) -> (Vec<u8>, i32) {
    let round_up = digits.get(SIGNIFICANT).is_some_and(|&d| d >= 5);
    digits.resize(SIGNIFICANT, 0);
    if round_up {
        let mut i = SIGNIFICANT;
        loop {
            if i == 0 {
                digits.insert(0, 1);
                digits.truncate(SIGNIFICANT);
                exp += 1;
                break;
            }
            i -= 1;
            if digits[i] == 9 {
                digits[i] = 0;
            } else {
                digits[i] += 1;
                break;
            }
        }
    }
    (digits, exp)
}

/// A number rounded to 10 significant digits, the way the student sees it.
pub fn tidy_number(n: f64) -> f64 {
    if !n.is_finite() {
        return n;
    }
    let (digits, exp) = split_scientific(&format!("{:.767e}", n.abs()));
    let (digits, exp) = round_significant(digits, exp);
    let mut text = String::new();
    text.push((b'0' + digits[0]) as char);
    text.push('.');
    text.extend(digits[1..].iter().map(|d| (b'0' + d) as char));
    text.push_str(&format!("e{exp}"));
    let magnitude: f64 = text.parse().unwrap_or(n.abs());
    if n.is_sign_negative() {
        -magnitude
    } else {
        magnitude
    }
}

fn format_number(n: f64) -> String {
    if n.is_nan() {
        return "NaN".to_string();
    }
    if n.is_infinite() {
        return if n < 0.0 { "-∞" } else { "∞" }.to_string();
    }
    if n == 0.0 {
        return "0".to_string();
    }
    let sign = if n < 0.0 { "-" } else { "" };
    let magnitude = n.abs();
    if magnitude.fract() == 0.0 && magnitude <= MAX_SAFE_INTEGER {
        return format!("{sign}{}", magnitude as u64);
    }
    let (digits, exp) = split_scientific(&format!("{magnitude:e}"));
    let (mut digits, exp) = round_significant(digits, exp);
    while digits.len() > 1 && digits.last() == Some(&0) {
        digits.pop();
    }
    let ch = |d: &u8| (b'0' + d) as char;
    let mut out = String::from(sign);
    if exp < 0 {
        out.push_str("0.");
        out.extend(std::iter::repeat_n('0', (-exp - 1) as usize));
        out.extend(digits.iter().map(ch));
    } else {
        let int_len = exp as usize + 1;
        for i in 0..int_len {
            out.push(digits.get(i).map_or('0', ch));
        }
        if digits.len() > int_len {
            out.push('.');
            out.extend(digits[int_len..].iter().map(ch));
        }
    }
    out
}

/// How a value looks when printed. Lists show their items joined with ", ", nested lists flattened.
pub fn format_value(v: &Value) -> String {
    let mut out = String::new();
    let mut first = true;
    let mut stack = vec![v.clone()];
    while let Some(value) = stack.pop() {
        match &value {
            Value::List(list) if !list.items().is_empty() => {
                stack.extend(list.items().iter().rev().cloned());
                continue;
            }
            _ => {}
        }
        if !first {
            out.push_str(", ");
        }
        first = false;
        match &value {
            Value::Number(n) => out.push_str(&format_number(*n)),
            Value::Text(t) => out.push_str(t),
            Value::Bool(b) => out.push_str(if *b { "yes" } else { "no" }),
            Value::Thing(t) => out.push_str(&t.shown()),
            Value::Group(g) => out.push_str(&g.label()),
            Value::List(_) => {}
        }
    }
    out
}

/// How many bytes `format_value(v)` would produce, worked out without building the text.
/// Counts are saturating, and the work stops once the answer is past `MAX_TEXT_BYTES`
/// (then the result is only known to be over the cap). Each distinct list is measured
/// once, so a list that holds the same list many times costs little.
pub fn shown_len(v: &Value) -> usize {
    // A shown value is a run of pieces joined by ", ": (pieces, bytes in the pieces).
    fn total((pieces, bytes): (usize, usize)) -> usize {
        pieces
            .saturating_sub(1)
            .saturating_mul(2)
            .saturating_add(bytes)
    }
    fn leaf(v: &Value) -> (usize, usize) {
        match v {
            Value::Number(n) => (1, format_number(*n).len()),
            Value::Text(t) => (1, t.len()),
            Value::Bool(b) => (1, if *b { 3 } else { 2 }),
            Value::List(_) => (1, 0),
            Value::Thing(t) => (1, t.shown().len()),
            Value::Group(g) => (1, g.label().len()),
        }
    }
    let Value::List(top) = v else {
        return total(leaf(v));
    };
    let mut done: HashMap<usize, (usize, usize)> = HashMap::new();
    let mut stack: Vec<(List, bool)> = vec![(top.clone(), false)];
    while let Some((list, visited)) = stack.pop() {
        if done.contains_key(&list.addr()) {
            continue;
        }
        let items = list.items();
        if items.is_empty() {
            done.insert(list.addr(), (1, 0));
            continue;
        }
        if !visited {
            stack.push((list.clone(), true));
            for item in items.iter() {
                if let Value::List(inner) = item
                    && !done.contains_key(&inner.addr())
                {
                    stack.push((inner.clone(), false));
                }
            }
            continue;
        }
        let mut sum = (0usize, 0usize);
        for item in items.iter() {
            let part = match item {
                Value::List(inner) => done[&inner.addr()],
                other => leaf(other),
            };
            sum = (sum.0.saturating_add(part.0), sum.1.saturating_add(part.1));
        }
        if total(sum) > MAX_TEXT_BYTES {
            return total(sum);
        }
        done.insert(list.addr(), sum);
    }
    total(done[&top.addr()])
}

fn plain(text: &str) -> String {
    text.trim().to_lowercase()
}

/// Monsoon's `is`: numbers by tidy value, text ignoring capitals and edge spaces, lists item by item.
pub fn same(a: &Value, b: &Value) -> bool {
    let mut stack = vec![(a.clone(), b.clone())];
    while let Some((x, y)) = stack.pop() {
        let equal = match (&x, &y) {
            (Value::Number(p), Value::Number(q)) => tidy_number(*p) == tidy_number(*q),
            (Value::Text(p), Value::Text(q)) => plain(p) == plain(q),
            (Value::Bool(p), Value::Bool(q)) => p == q,
            (Value::Thing(p), Value::Thing(q)) => p.id == q.id,
            (Value::Group(p), Value::Group(q)) => p == q,
            (Value::List(p), Value::List(q)) => {
                if p.ptr_eq(q) {
                    true
                } else {
                    let (pi, qi) = (p.items(), q.items());
                    if pi.len() != qi.len() {
                        false
                    } else {
                        stack.extend(pi.iter().cloned().zip(qi.iter().cloned()));
                        true
                    }
                }
            }
            _ => false,
        };
        if !equal {
            return false;
        }
    }
    true
}

/// What `ask` gives back: a number when the answer looks like one, otherwise the text as typed.
pub fn to_answer(typed: &str) -> Value {
    let trimmed = typed.trim_matches(|c: char| c.is_whitespace() || c == '\u{feff}');
    let body = trimmed.strip_prefix('-').unwrap_or(trimmed);
    let (whole, fraction) = match body.split_once('.') {
        Some((w, f)) => (w, Some(f)),
        None => (body, None),
    };
    let digits = |s: &str| !s.is_empty() && s.bytes().all(|b| b.is_ascii_digit());
    if digits(whole)
        && fraction.is_none_or(digits)
        && let Ok(x) = trimmed.parse::<f64>()
        && x.is_finite()
    {
        return Value::Number(x);
    }
    Value::Text(typed.into())
}
