//! What each Monsoon operation does at run time, and the message when it can't.

use crate::ast::{Dir, Prop};
use crate::ast::KeySet;
use crate::engine::{Behaviour, Colour, Engine, ShapeKind, Target, ThingId};
use crate::moving::WanderState;
use crate::errors::{
    GROUP_EMPTY, GROUP_MANY, GROUP_NOT_HERE, LIST_TOO_BIG, MonsoonError, NEEDS_TEXT, NO_COLOUR, PICTURE_ONLY, PICTURE_RUNTIME, SIZE_POSITIVE, SPEED_NEGATIVE,
    TEXT_ONLY, TEXT_TOO_LONG, TOO_BIG,
};
use crate::value::{List, Value, format_value, same, shown_len, tidy_number};
use unicode_segmentation::UnicodeSegmentation;

pub const LIST_IN_ITSELF: &str = "A list can't be put inside itself.";

type Res<T> = Result<T, MonsoonError>;

fn fail<T>(line: usize, message: impl Into<String>) -> Res<T> {
    Err(MonsoonError::new(line, message))
}

/// The whole number a value shows as (so 3.0000000000000004 counts as 3).
fn whole(v: &Value) -> Option<f64> {
    match v {
        Value::Number(x) => {
            let t = tidy_number(*x);
            (t.is_finite() && t.fract() == 0.0).then_some(t)
        }
        _ => None,
    }
}

fn plain(s: &str) -> String {
    s.trim().to_lowercase()
}

/// How a list is named in a message: its name in backticks, or "This list".
fn named(label: Option<&str>) -> String {
    match label {
        Some(l) => format!("`{l}`"),
        None => "This list".to_string(),
    }
}

fn plural(n: usize, word: &str) -> String {
    format!("{n} {word}{}", if n == 1 { "" } else { "s" })
}

/// How a value looks when shown, or the too-long error when that text would pass the cap.
/// The size is worked out first, so a huge text is never built just to be refused.
pub fn show(v: &Value, line: usize) -> Res<String> {
    if shown_len(v) > MAX_TEXT_BYTES {
        return fail(line, TEXT_TOO_LONG);
    }
    Ok(format_value(v))
}

fn quoted(v: &Value, line: usize) -> Res<String> {
    match v {
        Value::Text(s) => Ok(format!("\"{s}\"")),
        other => show(other, line),
    }
}

fn need_list<'a>(op: &str, v: &'a Value, line: usize, label: Option<&str>) -> Res<&'a List> {
    match v {
        Value::List(l) => Ok(l),
        _ => {
            let who = label.map_or("this".to_string(), |l| format!("`{l}`"));
            fail(line, format!("`{op}` needs a list, but {who} isn't one."))
        }
    }
}

fn numbers(op: &str, a: &Value, b: &Value, line: usize) -> Res<(f64, f64)> {
    match (a, b) {
        (Value::Number(x), Value::Number(y)) => Ok((*x, *y)),
        _ => fail(line, format!("`{op}` only works with numbers.")),
    }
}

fn compare(op: &str, a: &Value, b: &Value, line: usize) -> Res<(f64, f64)> {
    numbers(op, a, b, line).map(|(x, y)| (tidy_number(x), tidy_number(y)))
}

fn finite(x: f64, line: usize) -> Res<Value> {
    if x.is_finite() {
        Ok(Value::Number(x))
    } else {
        fail(line, TOO_BIG)
    }
}

pub fn add(a: &Value, b: &Value, line: usize) -> Res<Value> {
    if matches!(a, Value::List(_)) || matches!(b, Value::List(_)) {
        return fail(
            line,
            "`+` can't join a list. To put something in a list, use `add`.",
        );
    }
    match (a, b) {
        (Value::Number(x), Value::Number(y)) => finite(x + y, line),
        (Value::Text(_), _) | (_, Value::Text(_)) => {
            // Check the size first, so a huge text is never copied just to be refused.
            if too_long(shown_len(a), shown_len(b)) {
                return fail(line, TEXT_TOO_LONG);
            }
            Ok(Value::Text(
                format!("{}{}", format_value(a), format_value(b)).into(),
            ))
        }
        _ => fail(line, "`+` only works with numbers."),
    }
}

pub fn sub(a: &Value, b: &Value, line: usize) -> Res<Value> {
    let (x, y) = numbers("-", a, b, line)?;
    finite(x - y, line)
}

pub fn mul(a: &Value, b: &Value, line: usize) -> Res<Value> {
    let (x, y) = numbers("*", a, b, line)?;
    finite(x * y, line)
}

pub fn div(a: &Value, b: &Value, line: usize) -> Res<Value> {
    let (x, y) = numbers("/", a, b, line)?;
    if y == 0.0 {
        return fail(line, "You can't divide by zero.");
    }
    finite(x / y, line)
}

pub fn neg(a: &Value, line: usize) -> Res<Value> {
    match a {
        Value::Number(x) => Ok(Value::Number(-x)),
        _ => fail(line, "`-` only works with numbers."),
    }
}

pub fn is(a: &Value, b: &Value) -> bool {
    same(a, b)
}

pub fn is_not(a: &Value, b: &Value) -> bool {
    !same(a, b)
}

pub fn more(a: &Value, b: &Value, line: usize) -> Res<bool> {
    compare("is more than", a, b, line).map(|(x, y)| x > y)
}

pub fn less(a: &Value, b: &Value, line: usize) -> Res<bool> {
    compare("is less than", a, b, line).map(|(x, y)| x < y)
}

pub fn at_least(a: &Value, b: &Value, line: usize) -> Res<bool> {
    compare("is at least", a, b, line).map(|(x, y)| x >= y)
}

pub fn at_most(a: &Value, b: &Value, line: usize) -> Res<bool> {
    compare("is at most", a, b, line).map(|(x, y)| x <= y)
}

pub fn contains(a: &Value, b: &Value, line: usize) -> Res<bool> {
    match a {
        Value::List(l) => Ok(l.items().iter().any(|x| same(x, b))),
        Value::Text(s) => Ok(plain(s).contains(&plain(&show(b, line)?))),
        _ => fail(line, "`contains` only works with text and lists."),
    }
}

pub fn yes_no(v: &Value, keyword: &str, line: usize) -> Res<bool> {
    match v {
        Value::Bool(b) => Ok(*b),
        _ => fail(
            line,
            format!("`{keyword}` needs a check that is yes or no, like `score is 5`."),
        ),
    }
}

pub fn item(list: &Value, index: &Value, line: usize, label: Option<&str>) -> Res<Value> {
    let l = need_list("item … of", list, line, label)?;
    let items = l.items();
    if let Some(n) = whole(index)
        && n >= 1.0
        && n <= items.len() as f64
    {
        return Ok(items[n as usize - 1].clone());
    }
    fail(
        line,
        format!(
            "{} has {}, so there is no item {}.",
            named(label),
            plural(items.len(), "item"),
            show(index, line)?
        ),
    )
}

pub fn length(v: &Value, line: usize) -> Res<f64> {
    match v {
        Value::List(l) => Ok(l.items().len() as f64),
        Value::Text(s) => Ok(s.graphemes(true).count() as f64),
        _ => fail(line, "`length of` only works with text and lists."),
    }
}

/// True when `target` is `value` or is reachable from it through nested lists.
fn reaches(value: &Value, target: &List) -> bool {
    let mut stack: Vec<List> = Vec::new();
    let mut seen: Vec<List> = Vec::new();
    if let Value::List(l) = value {
        stack.push(l.clone());
    }
    while let Some(l) = stack.pop() {
        if l.ptr_eq(target) {
            return true;
        }
        if seen.iter().any(|s| s.ptr_eq(&l)) {
            continue;
        }
        for inner in l.items().iter() {
            if let Value::List(i) = inner {
                stack.push(i.clone());
            }
        }
        seen.push(l);
    }
    false
}

/// The longest text Monsoon will build, in bytes.
pub const MAX_TEXT_BYTES: usize = 1 << 29;
/// The most items Monsoon will let one list hold.
pub const MAX_LIST_ITEMS: usize = 1 << 25;

/// True when joining texts of these byte lengths would pass the cap (cannot overflow).
pub fn too_long(left: usize, right: usize) -> bool {
    left.checked_add(right).is_none_or(|n| n > MAX_TEXT_BYTES)
}

/// True when a list that already holds `len` items may not take another.
pub fn list_is_full(len: usize) -> bool {
    len >= MAX_LIST_ITEMS
}

pub fn list_add(value: &Value, list: &Value, line: usize, label: Option<&str>) -> Res<()> {
    let l = need_list("add … to", list, line, label)?;
    if list_is_full(l.items().len()) {
        return fail(line, LIST_TOO_BIG);
    }
    if reaches(value, l) {
        return fail(line, LIST_IN_ITSELF);
    }
    l.push(value.clone());
    Ok(())
}

pub fn list_remove(value: &Value, list: &Value, line: usize, label: Option<&str>) -> Res<()> {
    let l = need_list("remove … from", list, line, label)?;
    // The borrow ends with this statement, before the list is changed.
    let found = l.items().iter().position(|x| same(x, value));
    match found {
        Some(i) => {
            l.remove_at(i);
            Ok(())
        }
        None => fail(
            line,
            format!(
                "{} doesn't have {} in it, so it can't be removed.",
                named(label),
                quoted(value, line)?
            ),
        ),
    }
}

pub fn iter_snapshot(list: &Value, line: usize, label: Option<&str>) -> Res<Vec<Value>> {
    let l = need_list("for each … in", list, line, label)?;
    let items = l.items().clone();
    Ok(items)
}

pub fn random(a: &Value, b: &Value, line: usize, r: f64) -> Res<f64> {
    let (Some(x), Some(y)) = (whole(a), whole(b)) else {
        return fail(
            line,
            "`random` needs two whole numbers, like `random 1 to 10`.",
        );
    };
    let (lo, hi) = (x.min(y), x.max(y));
    Ok(lo + (r * (hi - lo + 1.0)).floor())
}

pub fn random_item(list: &Value, line: usize, label: Option<&str>, r: f64) -> Res<Value> {
    let l = need_list("random item of", list, line, label)?;
    let items = l.items();
    if items.is_empty() {
        return fail(
            line,
            format!("{} has 0 items, so there is no item 1.", named(label)),
        );
    }
    let i = ((r * items.len() as f64).floor() as usize).min(items.len() - 1);
    Ok(items[i].clone())
}

/// JavaScript's `Math.round`: halves go up.
pub fn round(v: &Value, line: usize) -> Res<f64> {
    match v {
        Value::Number(x) => {
            let f = x.floor();
            Ok(if x - f >= 0.5 { f + 1.0 } else { f })
        }
        _ => fail(line, "`round` only works with numbers."),
    }
}

pub fn times(n: &Value, line: usize) -> Res<f64> {
    match whole(n) {
        Some(c) if c >= 0.0 => Ok(c),
        _ => fail(
            line,
            "`repeat` needs a whole number of times, like `repeat 3 times`.",
        ),
    }
}

pub fn range_bounds(from: &Value, to: &Value, line: usize) -> Res<(f64, f64)> {
    match (whole(from), whole(to)) {
        (Some(a), Some(b)) => Ok((a, b)),
        _ => fail(
            line,
            "`for each … from` needs whole numbers, like `for each n from 1 to 10`.",
        ),
    }
}

pub fn wait_seconds(v: &Value, line: usize) -> Res<f64> {
    match v {
        Value::Number(x) if *x >= 0.0 => Ok(*x),
        _ => fail(
            line,
            "`wait` needs a number of seconds, like `wait 1 second`.",
        ),
    }
}

// ---- shapes ----

const COLOUR_LIST: &str =
    "red, orange, yellow, green, blue, purple, pink, brown, black, white, grey";

/// How a value's kind is named in a message.
fn kind_name(v: &Value) -> &'static str {
    match v {
        Value::Number(_) => "a number",
        Value::Text(_) => "text",
        Value::Bool(_) => "yes/no",
        Value::List(_) => "a list",
        Value::Thing(_) => "a shape",
        Value::Group(_) => "a group",
    }
}

/// The value for a thing, with its label.
pub fn thing_value(stage: &Engine, id: ThingId) -> Value {
    let t = stage.thing(id);
    Value::Thing(crate::value::Thing { id, kind: t.kind, label: t.label.clone() })
}

/// The message for a thing that was taken out of the game.
fn removed_message(stage: &Engine, id: ThingId) -> String {
    let t = stage.thing(id);
    let name = match t.group {
        Some(g) => stage.group_name(g).to_string(),
        None => t.kind.name().to_string(),
    };
    format!("That {name} has been removed from the game.")
}

fn not_a_shape<T>(word: &str, v: &Value, line: usize) -> Res<T> {
    fail(
        line,
        format!(
            "`{word}` needs a shape, like `ball = circle red`, but this is {}.",
            kind_name(v)
        ),
    )
}

/// The shape a value is, or the message for a value that isn't one or was removed.
/// A group with one thing in the current area is that thing; a group with more or none is an
/// error.
fn shape_of(word: &str, v: &Value, stage: &Engine, line: usize) -> Res<ThingId> {
    match v {
        Value::Thing(t) => {
            if stage.thing(t.id).removed {
                return fail(line, removed_message(stage, t.id));
            }
            Ok(t.id)
        }
        Value::Group(g) => {
            let members = stage.members(g.id);
            match members.len() {
                1 => Ok(members[0]),
                0 if !stage.all_members(g.id).is_empty() => fail(line, GROUP_NOT_HERE.replace("{name}", &g.name)),
                0 => fail(line, GROUP_EMPTY.replace("{name}", &g.name)),
                n => fail(
                    line,
                    GROUP_MANY.replace("{name}", &g.name).replace("{n}", &n.to_string()),
                ),
            }
        }
        other => not_a_shape(word, other, line),
    }
}

/// Every shape a command reaches: the shape itself, or every member of a group.
fn shapes_of(word: &str, v: &Value, stage: &Engine, line: usize) -> Res<Vec<ThingId>> {
    match v {
        Value::Group(g) => Ok(stage.members(g.id)),
        other => shape_of(word, other, stage, line).map(|id| vec![id]),
    }
}

fn number_for(word: &str, example: &str, v: &Value, line: usize) -> Res<f64> {
    match v {
        Value::Number(x) => Ok(*x),
        _ => fail(line, format!("`{word}` needs a number, like `{example}`.")),
    }
}

/// A number for a position: it must be a finite number.
fn finite_for(word: &str, example: &str, v: &Value, line: usize) -> Res<f64> {
    let n = number_for(word, example, v, line)?;
    if n.is_finite() { Ok(n) } else { fail(line, TOO_BIG) }
}

fn size_for(v: &Value, line: usize) -> Res<f64> {
    let size = number_for("size of", "size of ball = 2", v, line)?;
    if size.is_infinite() || size.is_nan() {
        fail(line, TOO_BIG)
    } else if size > 0.0 {
        Ok(size)
    } else {
        fail(line, SIZE_POSITIVE)
    }
}

/// A value as a colour: its shown form must be a colour's name.
pub fn colour_for(v: &Value, line: usize) -> Res<Colour> {
    let shown = show(v, line)?;
    match Colour::from_name(&shown) {
        Some(c) => Ok(c),
        None => fail(
            line,
            format!("Monsoon doesn't know the colour \"{shown}\". Colours: {COLOUR_LIST}."),
        ),
    }
}

/// Makes a shape from colour, size, x, y and text values.
#[allow(clippy::too_many_arguments)]
pub fn make_shape(
    stage: &mut Engine,
    kind: ShapeKind,
    colour: &Value,
    size: &Value,
    x: &Value,
    y: &Value,
    text: &Value,
    on_screen: bool,
    line: usize,
) -> Res<Value> {
    let colour = colour_for(colour, line)?;
    let size = size_for(size, line)?;
    let x = number_for("x of", "x of ball = 5", x, line)?;
    let y = number_for("y of", "y of ball = 5", y, line)?;
    let text = if kind == ShapeKind::Text { show(text, line)? } else { String::new() };
    let id = stage.make_on(kind, colour, size, x, y, text, on_screen);
    Ok(thing_value(stage, id))
}

/// The picture a name (a built-in or a file the program names) stands for.
fn picture_named(stage: &Engine, name: &str, line: usize) -> Res<crate::assets::PictureId> {
    match stage.names().picture(name) {
        Some(p) => Ok(p),
        None => fail(line, PICTURE_RUNTIME.replace("{shown}", name)),
    }
}

/// Sets the ground to a picture, by its name or file.
pub fn set_ground(stage: &mut Engine, name: &str, line: usize) -> Res<()> {
    let picture = picture_named(stage, name, line)?;
    stage.set_ground(Some(picture));
    Ok(())
}

/// Makes a picture from its name or file and size, x and y values.
pub fn make_picture(stage: &mut Engine, name: &str, size: &Value, x: &Value, y: &Value, on_screen: bool, line: usize) -> Res<Value> {
    let picture = picture_named(stage, name, line)?;
    let size = size_for(size, line)?;
    let x = number_for("x of", "x of ball = 5", x, line)?;
    let y = number_for("y of", "y of ball = 5", y, line)?;
    let id = stage.make_picture_on(picture, size, x, y, on_screen);
    Ok(thing_value(stage, id))
}

pub fn move_shape(stage: &mut Engine, thing: &Value, dir: Dir, amount: &Value, line: usize) -> Res<()> {
    let ids = shapes_of("move", thing, stage, line)?;
    let n = number_for("move", "move ball left 1", amount, line)?;
    let (dx, dy) = match dir {
        Dir::Left => (-n, 0.0),
        Dir::Right => (n, 0.0),
        Dir::Up => (0.0, -n),
        Dir::Down => (0.0, n),
    };
    // Farthest along the move first, so a solid group is not blocked by its own members.
    // The sort is stable: ties keep the order they were made in.
    let mut ids = ids;
    let sign = |v: f64| if v > 0.0 { 1.0 } else if v < 0.0 { -1.0 } else { 0.0 };
    let (sx, sy) = (sign(dx), sign(dy));
    ids.sort_by(|&a, &b| {
        let (a, b) = (stage.thing(a), stage.thing(b));
        let (ka, kb) = (a.x * sx + a.y * sy, b.x * sx + b.y * sy);
        kb.partial_cmp(&ka).unwrap_or(std::cmp::Ordering::Equal)
    });
    for id in ids {
        let t = stage.thing(id);
        if !(t.x + dx).is_finite() || !(t.y + dy).is_finite() {
            return fail(line, TOO_BIG);
        }
        stage.move_by(id, dx, dy);
    }
    Ok(())
}

pub fn move_to(stage: &mut Engine, thing: &Value, x: &Value, y: &Value, line: usize) -> Res<()> {
    let ids = shapes_of("move", thing, stage, line)?;
    let x = number_for("move to", "move ball to 3, 4", x, line)?;
    let y = number_for("move to", "move ball to 3, 4", y, line)?;
    if !x.is_finite() || !y.is_finite() {
        return fail(line, TOO_BIG);
    }
    for id in ids {
        stage.jump(id, x, y);
    }
    Ok(())
}

/// `add coin at 7, 2`: a new member of the group, with the legend's picture.
pub fn add_to_group(stage: &mut Engine, group: &Value, x: &Value, y: &Value, line: usize) -> Res<()> {
    let Value::Group(g) = group else {
        return fail(line, crate::errors::ADD_GROUP_ONLY);
    };
    let x = finite_for("add … at", "add coin at 7, 2", x, line)?;
    let y = finite_for("add … at", "add coin at 7, 2", y, line)?;
    stage.add_member(g.id, x, y);
    Ok(())
}

fn prop_word(prop: Prop) -> &'static str {
    match prop {
        Prop::X => "x of",
        Prop::Y => "y of",
        Prop::Size => "size of",
        Prop::Colour => "colour of",
        Prop::Text => "text of",
        Prop::Picture => "picture of",
        Prop::Speed => "speed of",
    }
}

pub fn get_prop(stage: &Engine, prop: Prop, thing: &Value, line: usize) -> Res<Value> {
    let id = shape_of(prop_word(prop), thing, stage, line)?;
    let t = stage.thing(id);
    Ok(match prop {
        Prop::X => Value::Number(t.x),
        Prop::Y => Value::Number(t.y),
        Prop::Size => Value::Number(t.size),
        Prop::Speed => Value::Number(t.speed),
        Prop::Colour if t.kind == ShapeKind::Picture => return fail(line, NO_COLOUR),
        Prop::Colour => Value::Text(t.colour.name().into()),
        Prop::Text if t.kind == ShapeKind::Text => Value::Text(t.text.as_str().into()),
        Prop::Text => return fail(line, TEXT_ONLY),
        Prop::Picture => match t.picture {
            Some(p) => Value::Text(stage.names().picture_name(p).into()),
            None => return fail(line, PICTURE_ONLY),
        },
    })
}

fn speed_for(v: &Value, line: usize) -> Res<f64> {
    let n = number_for("speed of", "speed of hero = 2", v, line)?;
    if n.is_nan() || n.is_infinite() {
        fail(line, TOO_BIG)
    } else if n < 0.0 {
        fail(line, SPEED_NEGATIVE)
    } else {
        Ok(n)
    }
}

pub fn set_prop(stage: &mut Engine, prop: Prop, thing: &Value, value: &Value, line: usize) -> Res<()> {
    if prop == Prop::Speed
        && let Value::Group(g) = thing
    {
        let speed = speed_for(value, line)?;
        stage.set_group_speed(g.id, speed);
        return Ok(());
    }
    // A group's size, colour, text and picture change in every area; its place only here.
    let ids = match thing {
        Value::Group(g) if !matches!(prop, Prop::X | Prop::Y) => stage.all_members(g.id),
        _ => shapes_of(prop_word(prop), thing, stage, line)?,
    };
    for id in ids {
        set_prop_of(stage, id, prop, value, line)?;
    }
    Ok(())
}

fn set_prop_of(stage: &mut Engine, id: ThingId, prop: Prop, value: &Value, line: usize) -> Res<()> {
    match prop {
        Prop::X => {
            let x = finite_for("x of", "x of ball = 5", value, line)?;
            let y = stage.thing(id).y;
            stage.jump(id, x, y);
        }
        Prop::Y => {
            let y = finite_for("y of", "y of ball = 5", value, line)?;
            let x = stage.thing(id).x;
            stage.jump(id, x, y);
        }
        Prop::Speed => stage.thing_mut(id).speed = speed_for(value, line)?,
        Prop::Size => {
            stage.thing_mut(id).size = size_for(value, line)?;
            stage.reindex(id);
        }
        Prop::Colour => {
            if stage.thing(id).kind == ShapeKind::Picture {
                return fail(line, NO_COLOUR);
            }
            stage.thing_mut(id).colour = colour_for(value, line)?
        }
        Prop::Text => {
            if stage.thing(id).kind != ShapeKind::Text {
                return fail(line, TEXT_ONLY);
            }
            stage.thing_mut(id).text = show(value, line)?;
            stage.reindex(id);
        }
        Prop::Picture => {
            if stage.thing(id).kind != ShapeKind::Picture {
                return fail(line, PICTURE_ONLY);
            }
            let Value::Text(name) = value else {
                return fail(line, NEEDS_TEXT);
            };
            let picture = picture_named(stage, name, line)?;
            stage.thing_mut(id).picture = Some(picture);
        }
    }
    Ok(())
}

/// `hero moves with arrow keys`, `slime chases hero`, ...: on a thing, or on a group (its
/// members now and later).
pub fn behave(stage: &mut Engine, code: u8, thing: &Value, target: Option<&Value>, line: usize) -> Res<()> {
    let behaviour = match code {
        0 => Some(Behaviour::MovesWith(KeySet::Arrows)),
        1 => Some(Behaviour::MovesWith(KeySet::Wasd)),
        2 | 3 => {
            let t = match target {
                Some(Value::Thing(t)) => Target::Thing(t.id),
                Some(Value::Group(g)) => Target::Group(g.id),
                Some(other) => return not_a_shape(if code == 2 { "chases" } else { "follows" }, other, line),
                None => return fail(line, crate::errors::OUR_BUG),
            };
            Some(if code == 2 { Behaviour::Chases(t) } else { Behaviour::Follows(t) })
        }
        4 => Some(Behaviour::Wanders(WanderState::new())),
        _ => None,
    };
    match thing {
        Value::Group(g) => stage.set_group_behaviour(g.id, behaviour),
        other => {
            let id = shape_of("behaviour", other, stage, line)?;
            stage.set_behaviour(id, behaviour);
        }
    }
    Ok(())
}

/// `camera follows hero`: the camera follows a thing, or the only member of a group.
pub fn camera_follows(stage: &mut Engine, target: &Value, line: usize) -> Res<()> {
    let id = shape_of("camera follows", target, stage, line)?;
    stage.set_camera(Some(Target::Thing(id)));
    Ok(())
}

pub fn remove_shape(stage: &mut Engine, thing: &Value, line: usize) -> Res<()> {
    for id in shapes_of("remove", thing, stage, line)? {
        stage.remove(id);
    }
    Ok(())
}
