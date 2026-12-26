//! J105-PT103: an array a function makes itself, held by its `let`s and `const`s alone, keeps what its elements are.
//!
//! Every place that names such a local is one of these: its own declaration, a whole statement `x = value;`,
//! `x.length` read, `x[i]` read and not called, `x.pop()`, `x.shift()`, `x.slice(...)`, `x.join(...)`, a for-of
//! over it, a whole statement `y = x;` where `y` is such a local too, or an argument of a function of the module
//! whose parameter is named in these ways only. So nothing else can reach the array, and nothing puts an element in:
//! what the elements are is what they were where the array was made (a `const` that is given to no other local may be
//! pushed to as well: `Lowerer::fill` meets what is put in). That is a fact of the VALUE bound (`own` with
//! `elem`, `sealed_fact`), met over every value the local is given, never the annotation.
//!
//! The scan is by text, comments blanked, like `own_arrays.rs`'s: a word it cannot place takes the proof away.

use super::code_words::Site;
use super::dead_zone::words_at;
use super::facts::sealed_fact;
use super::*;
use std::borrow::Cow;

/// `before` and `after`, the text around a place, without what may stand around an assignment's target and names the
/// same place: parentheses of its own (`(xs[0]) = v`, not a call's or an `if`'s), a `!`, an `as T` and a `<T>`. The one way every
/// test here looks at what is done to a place (J105-PT111).
fn around<'t>(before: &'t str, after: &'t str) -> (&'t str, &'t str) {
    let (mut before, mut after) = (before.trim_end(), after.trim_start());
    loop {
        if let Some(rest) = after.strip_prefix('!')
            && !rest.starts_with('=')
        {
            after = rest.trim_start();
        } else if first_word(after).is_some_and(|w| matches!(&*w, "as" | "satisfies")) {
            after = behind_type(after);
        } else if let Some(head) = asserted(before) {
            before = head.trim_end();
        } else if let (Some(head), Some(rest)) = (before.strip_suffix('('), after.strip_prefix(')'))
            && groups(head)
        {
            (before, after) = (head.trim_end(), rest.trim_start());
        } else {
            return (before, after);
        }
    }
}

/// `before` without the `<T>` it ends with. A comparison may be taken for one (`i < n && a > xs[0]`): what is left
/// of it then ends in no operator that writes.
fn asserted(before: &str) -> Option<&str> {
    if !before.ends_with('>') || before.ends_with("=>") {
        return None;
    }
    let mut depth = 0;
    for (at, c) in before.char_indices().rev() {
        match c {
            '>' if !before[..at].ends_with('=') => depth += 1,
            '<' => depth -= 1,
            ';' => return None,
            _ => {}
        }
        if depth == 0 {
            return Some(&before[..at]);
        }
    }
    None
}

/// `after`, which starts with an `as T`, behind the type.
fn behind_type(after: &str) -> &str {
    let mut depth = 0;
    for (at, c) in after.char_indices() {
        match c {
            '(' | '[' | '{' | '<' => depth += 1,
            ')' | ']' | '}' | ',' | ';' if depth == 0 => return &after[at..],
            '=' if depth == 0 && !after[at..].starts_with("=>") => return &after[at..],
            ')' | ']' | '}' => depth -= 1,
            '>' if !after[..at].ends_with('=') => depth -= 1,
            _ => {}
        }
    }
    ""
}

/// The word `text` starts with, a member's name aside.
fn first_word(text: &str) -> Option<Cow<'_, str>> {
    let (at, _, word, _) = words_at(text).next()?;
    (at == 0).then_some(word)
}

/// The word `text` ends with, a member's name aside.
fn last_word(text: &str) -> Option<Cow<'_, str>> {
    let (_, word, member) = end_word(text)?;
    (!member).then_some(word)
}

/// The word `text` ends with: where it starts, and whether it is a member's name.
fn end_word(text: &str) -> Option<(usize, Cow<'_, str>, bool)> {
    let ident = |c: char| c.is_alphanumeric() || "_$\\".contains(c) || !c.is_ascii();
    let mut from = text.rfind(|c| !ident(c)).unwrap_or(0);
    if text[from..].starts_with('}') {
        // The end of an escape, it may be (`\u{66}oo`): the word starts somewhere before.
        from = 0;
    } else {
        // The dots before it tell a member from what is spread.
        from = text[..from].trim_end_matches('.').len();
    }
    let (at, end, word, member) = words_at(&text[from..]).last()?;
    (from + end == text.len()).then_some((from + at, word, member))
}

/// A `(` behind `head` groups an expression: it is no call's and no statement's own.
fn groups(head: &str) -> bool {
    let head = head.trim_end();
    if !head.ends_with(|c: char| c.is_alphanumeric() || "_$}".contains(c) || !c.is_ascii()) {
        return true;
    }
    match last_word(head) {
        Some(word) => matches!(
            &*word,
            "return"
                | "delete"
                | "typeof"
                | "void"
                | "in"
                | "of"
                | "case"
                | "do"
                | "else"
                | "await"
                | "yield"
                | "throw"
                | "new"
                | "instanceof"
                | "default"
        ),
        None => head.ends_with('}'),
    }
}

/// The place between `before` and `after` is written: assigned, counted, deleted, or a target of a pattern or of a
/// `for` head.
fn written(before: &str, after: &str) -> bool {
    let (before, after) = around(before, after);
    let head = before
        .strip_suffix('(')
        .and_then(|head| last_word(head.trim_end()));
    writes(after)
        || in_pattern(after)
        || before.ends_with("++")
        || before.ends_with("--")
        || last_word(before).as_deref() == Some("delete")
        || matches!(head.as_deref(), Some("for" | "await"))
            && matches!(first_word(after).as_deref(), Some("of" | "in"))
}

/// What `before` and `after`, the text around a name, do with the array: they read it and keep nothing (`pushed`: or
/// add to it).
fn reads(before: &str, after: &str, pushed: bool) -> bool {
    if let Some(rest) = after.strip_prefix('.') {
        let end = rest
            .find(|c: char| !(c.is_ascii_alphanumeric() || c == '_'))
            .unwrap_or(rest.len());
        let (member, rest) = (&rest[..end], &rest[end..]);
        return match member {
            "length" => !written(before, rest),
            "pop" | "shift" | "slice" | "join" => rest.starts_with('('),
            "push" => pushed && rest.starts_with('('),
            _ => false,
        };
    }
    if !after.starts_with('[') {
        return false;
    }
    let mut depth = 0;
    for (at, c) in after.char_indices() {
        match c {
            '[' | '(' | '{' => depth += 1,
            ']' | ')' | '}' => depth -= 1,
            // A text, a pattern or a comment in the index may hold a bracket.
            '"' | '\'' | '`' | '/' | '\\' => return false,
            _ => {}
        }
        if depth == 0 {
            let rest = after[at + 1..].trim_start();
            return !written(before, rest) && !calls(rest);
        }
    }
    false
}

/// `rest`, the text behind a place, writes to it (`=`, `+=`, `++`), a `!` of TypeScript aside.
fn writes(rest: &str) -> bool {
    let rest = rest.trim_start();
    let end = rest
        .find(|c: char| !"=+-*/%&|^<>?!".contains(c))
        .unwrap_or(rest.len());
    let word = &rest[..end];
    // `x! = 1` and `x != 1`: the space tells them apart, so a `!` alone looks on.
    if word == "!" || word == "!!" {
        return writes(&rest[end..]);
    }
    let compares = ["==", "===", "!=", "!==", "<=", ">=", "!===", "!<=", "!>="];
    word.contains("++") || word.contains("--") || word.contains('=') && !compares.contains(&word)
}

/// `rest`, the text behind an element, calls it (`xs[i]()`, `(xs[i] as F)()`), so it may get the array as `this`.
fn calls(rest: &str) -> bool {
    let rest = rest.trim_start_matches(|c: char| c == '!' || c == ')' || c.is_whitespace());
    let cast = words_at(rest)
        .next()
        .is_some_and(|(at, _, word, _)| at == 0 && matches!(&*word, "as" | "satisfies"));
    cast || rest.starts_with(['(', '`', '<', '/'])
        && !rest.starts_with("<=")
        && !rest.starts_with("< ")
        || rest.starts_with("?.")
}

/// `rest`, the text behind an element, ends a pattern that writes it (`[xs[0], y] = pair`).
fn in_pattern(rest: &str) -> bool {
    let mut depth = 0i32;
    let mut chars = rest.char_indices();
    while let Some((at, c)) = chars.next() {
        match c {
            // A bracket or a `;` in a text or a pattern, a default's, ends nothing.
            '"' | '\'' | '`' | '/' if c != '/' || starts_pattern(&rest[..at]) => {
                let mut class = false;
                while let Some((_, x)) = chars.next() {
                    match x {
                        '\\' => drop(chars.next()),
                        '[' if c == '/' => class = true,
                        ']' if c == '/' => class = false,
                        x if x == c && !class => break,
                        _ => {}
                    }
                }
            }
            '[' | '(' | '{' => depth += 1,
            ']' | '}' | ')' if depth > 0 => depth -= 1,
            ']' | '}' => {
                let behind = rest[at + 1..].trim_start();
                let word = words_at(behind).next();
                if behind.starts_with('=') && !behind.starts_with("==")
                    || word.is_some_and(|(at, _, w, _)| at == 0 && matches!(&*w, "of" | "in"))
                {
                    return true;
                }
            }
            ')' | ';' => return false,
            _ => {}
        }
    }
    false
}

/// A `/` behind `before` starts a pattern, it divides nothing.
fn starts_pattern(before: &str) -> bool {
    before
        .trim_end()
        .ends_with(|c: char| "=(,:[!&|?{};+-*%<>~^".contains(c))
}

/// `before` ends where a statement begins.
fn statement(before: &str) -> bool {
    let before = before.trim_end();
    before.is_empty()
        || before.ends_with([';', '{', '}'])
        || before.ends_with("else") && !before.ends_with(".else")
}

/// The function and the position the argument behind `before` is given at: `f(a, x` is `f`, 1.
fn argument_of(before: &str) -> Option<(&str, usize)> {
    let (mut depth, mut index) = (0, 0);
    for (at, c) in before.char_indices().rev() {
        match c {
            ')' | ']' | '}' => depth += 1,
            '(' if depth == 0 => {
                let head = &before[..at];
                let (start, _, member) = end_word(head)?;
                let spelled = &head[start..];
                return (!member && !spelled.contains('\\')).then_some((spelled, index));
            }
            '(' | '[' | '{' => depth -= 1,
            ',' if depth == 0 => index += 1,
            // A text or a pattern may hold a bracket, and after a spread a position is not known.
            '"' | '\'' | '`' | '/' | ';' => return None,
            '.' if before[..at].ends_with("..") => return None,
            _ => {}
        }
        if depth < 0 {
            return None;
        }
    }
    None
}

/// Every place of `text` that names an array, those at `sites` (`declared` aside), only reads it: `alias` answers for the
/// local it is given to, `takes` for a function's parameter.
fn held(
    text: &str,
    mut sites: impl Iterator<Item = Site>,
    declared: usize,
    pushed: bool,
    alias: &dyn Fn(&str) -> bool,
    takes: &dyn Fn(&str, usize) -> bool,
) -> bool {
    sites.all(|(at, end, member)| {
        if member || at == declared {
            return true;
        }
        let before = text[..at].trim_end();
        let after = text[end..].trim_start();
        let last = last_word(before).unwrap_or_default();
        if matches!(&*last, "delete" | "function" | "class") {
            return false;
        }
        if reads(before, after, pushed) {
            return !before.ends_with("...");
        }
        if after.starts_with('=') && !after.starts_with("==") && !after.starts_with("=>") {
            return statement(before);
        }
        if after.starts_with(')') && last == "of" {
            return true;
        }
        if after.starts_with(';')
            && let Some(head) = before.strip_suffix('=')
            && let head = head.trim_end()
            && let Some((start, to, false)) = end_word(head)
        {
            return statement(&head[..start]) && alias(&to);
        }
        after.starts_with([',', ')'])
            && argument_of(before).is_some_and(|(f, index)| takes(f, index))
    })
}

/// An element of `array`, a list nothing else reaches: what its elements are, or `undefined`.
pub(super) fn held_element(array: &Py) -> Option<Fact> {
    let elem = array
        .elem
        .as_deref()
        .filter(|_| array.own && array.is_list)?;
    let undefined = Fact {
        is_undef: true,
        ..Fact::default()
    };
    Some(if elem.top {
        undefined
    } else {
        elem.shallow().meet(&undefined)
    })
}

impl Lowerer<'_> {
    /// `value`, the call `c`: what `xs.pop()` or `xs.shift()` answers of such a local.
    pub(super) fn taken_element(&mut self, c: &CallExpression<'_>, value: Py) -> Py {
        let Expression::StaticMemberExpression(m) = strip(&c.callee) else {
            return value;
        };
        let taken = matches!(m.property.name.as_str(), "pop" | "shift")
            && ["_js_m_pop(", "_js_m_shift("]
                .iter()
                .any(|w| value.code.starts_with(w));
        let Expression::Identifier(id) = strip(&m.object) else {
            return value;
        };
        let Some(key) = self.var_key(id.name.as_str()) else {
            return value;
        };
        if value.top || !taken || !self.text_arrays.contains(&key) {
            return value;
        }
        let array = Py::atom("").with_fact(self.current(&key).as_ref());
        if array.top || !array.own || !array.is_list {
            return value;
        }
        let xs = value
            .code
            .strip_prefix("_js_m_pop(")
            .and_then(|c| c.strip_suffix(')'));
        // A list made here, never frozen and with no hole.
        let value = match xs.filter(|xs| is_name(xs)) {
            Some(xs) => Py::atom(format!("({xs}.pop() if {xs} else _JS_UNDEFINED)")),
            None => value,
        };
        value.with_fact(Some(&held_element(&array).unwrap_or_default()))
    }

    /// Notes the parameters of the module function `name` that it only reads as `held` says.
    pub(super) fn note_readers(&mut self, name: &str, params: &FormalParameters<'_>, whole: Span) {
        // J105-PT111: from the parameters on: a default or a pattern beside it may keep or change the array.
        let at = Span::new(params.span.start, whole.end);
        let words = self.code_words();
        // `arguments` of any function: `arguments[0]` is the array too.
        if !whole.contains_inclusive(params.span) || words.sites("arguments", at).next().is_some() {
            return;
        }
        let mut readers = Vec::new();
        for (index, p) in params.items.iter().enumerate() {
            let BindingPattern::BindingIdentifier(id) = &p.pattern else {
                continue;
            };
            if p.initializer.is_none()
                && held(
                    words.code(at),
                    words.sites(id.name.as_str(), at),
                    (id.span.start - at.start) as usize,
                    false,
                    &|_| false,
                    &|_, _| false,
                )
            {
                readers.push((name.to_string(), index));
            }
        }
        self.array_readers.extend(readers);
    }

    /// The local `id`, a `let` or a `const` being declared as `fact`: what its binding keeps, where it is such an
    /// array.
    pub(super) fn text_array(
        &mut self,
        id: &BindingIdentifier<'_>,
        fact: &Fact,
        konst: bool,
    ) -> Option<Fact> {
        let key = self.var_key(id.name.as_str())?;
        if !fact.own || !(fact.list || fact.top) {
            return None;
        }
        let block = self.open_blocks.last()?.span();
        let words = self.code_words();
        let text = words.code(block);
        let declared = id.span.start.checked_sub(block.start)? as usize;
        let alias = |to: &str| {
            self.var_key(to)
                .is_some_and(|key| self.text_arrays.contains(&key))
        };
        let takes = |f: &str, index: usize| {
            self.array_readers.contains(&(f.to_string(), index))
                && !self.is_scoped(f)
                && self.sigs.get(f).is_some_and(|sig| !self.ctx.rebound.contains(&sig.py))
                // Every other place that names `f` calls it: nothing in the block declares its own.
                && words.sites(f, block).all(|(at, end, member)| {
                    member
                        || text[end..].trim_start().starts_with('(')
                            && !text[..at].trim_end().trim_end_matches('*').trim_end().ends_with("function")
                })
        };
        let name = id.name.as_str();
        let none = |_: &str| false;
        let sites = || words.sites(name, block);
        if !held(text, sites(), declared, false, &alias, &takes)
            && !(konst && held(text, sites(), declared, true, &none, &takes))
        {
            return None;
        }
        self.text_arrays.insert(key);
        Some(sealed_fact(fact))
    }

    /// What the binding `key` keeps of `fact`, a value it is assigned.
    pub(super) fn kept_fact(&self, key: &Key, fact: &Fact) -> Fact {
        if fact.own && self.text_arrays.contains(key) {
            sealed_fact(fact)
        } else {
            fact.shallow()
        }
    }
}

#[cfg(test)]
mod tests {
    use super::{held, words_at};

    #[test]
    fn a_place_that_keeps_or_changes_the_array_takes_the_proof_away() {
        let ok = |text: &str| {
            let named = words_at(text).filter(|(_, _, word, _)| word == "xs");
            let sites = named.map(|(at, end, _, member)| (at, end, member));
            held(text, sites, 4, false, &|to| to == "ys", &|f, at| {
                f == "size" && at == 0
            })
        };
        for yes in [
            "let xs = []; xs = f(); return xs.length;",
            "let xs = []; if (xs.length === 0) { xs = []; }",
            "let xs = []; const x = xs.pop()!.length + xs[xs.length - 1]!.length;",
            "let xs = []; if (xs[0] !== y && xs[i]! < z) f(xs[0], xs[i]);",
            "let xs = []; for (const x of xs) g(x);",
            "let xs = []; ys = xs; n = size(xs, 1);",
            "let xs = []; return { a: xs[0] };",
            "let xs = []; o.xs = 3;",
            "let xs = []; n = (xs.length as number) + 1; m = xs.length as number;",
            "let xs = []; if (xs[0]) ++n; while (xs[1]) n = 0;",
            "let xs = []; n = (xs[0]) + (xs.length); f((xs[0]), [xs[0], ')'], b);",
            "let xs = []; if (i < n && a > xs[0]) ++n; if (xs[0] in o) f();",
            "let xs = []; const [a, b] = [(xs[0]), xs[1] * 2];",
        ] {
            assert!(ok(yes), "{yes}");
        }
        for no in [
            "let xs = []; xs[0] = 1;",
            "let xs = []; xs[0] += 1;",
            "let xs = []; xs[0]! = 1;",
            "let xs = []; xs[0]++;",
            "let xs = []; --xs[0];",
            "let xs = []; xs[0]();",
            "let xs = []; (xs[0] as F)();",
            "let xs = []; xs[0]?.();",
            "let xs = []; [xs[0], y] = [1, 2];",
            "let xs = []; ({ a: xs[0] } = o);",
            "let xs = []; for ([xs[0]] of o) f();",
            "let xs = []; delete xs[0];",
            "let xs = []; xs.length = 3;",
            "let xs = []; xs.length += 3;",
            "let xs = []; xs.length++;",
            "let xs = []; xs.push(1);",
            "let xs = []; xs.map(f);",
            "let xs = []; f(xs);",
            "let xs = []; size(1, xs);",
            "let xs = []; size(...a, xs);",
            "let xs = []; o.size(xs);",
            "let xs = []; zs = xs;",
            "let xs = []; o.ys = xs;",
            "let xs = []; ys = zs = xs;",
            "let xs = []; f(xs = []);",
            "let xs = []; return xs;",
            "let xs = []; return { xs };",
            "let xs = []; return [xs];",
            "let xs = []; return () => xs;",
            "let xs = []; const f = (xs) => 1;",
            "let xs = []; g(...xs);",
            "let xs = []; xs ??= y;",
            "let xs = []; xs += y;",
            "let xs = []; [xs] = o;",
            "let xs = []; xs.at(0);",
            "let xs = []; xs.pop;",
            "let xs = []; (xs[0]) = 1;",
            "let xs = []; ((xs[0])!)! += 1;",
            "let xs = []; if (a) (xs[0]) = 1;",
            "let xs = []; (xs[0])++;",
            "let xs = []; ++(xs[0]);",
            "let xs = []; -- ( (xs[0]!) );",
            "let xs = []; ++(<any>xs[0]);",
            "let xs = []; (<Array<any>>xs[0]) = 1;",
            "let xs = []; (xs[0] as any) = 1;",
            "let xs = []; (xs as any)[0] = 1;",
            "let xs = []; (xs)[0] = 1;",
            "let xs = []; xs![0] = 1;",
            "let xs = []; delete (xs[0]);",
            "let xs = []; return (xs[0]) = 1;",
            "let xs = []; (xs.length) = 0;",
            "let xs = []; (xs.length as any) = 0;",
            "let xs = []; [xs.length as Array<any>[0] = 1] = o;",
            "let xs = []; if (a) { f(); } (xs[0]) = 1;",
            "let xs = []; --(xs.length);",
            "let xs = []; [xs.length] = [0];",
            "let xs = []; [(xs[0]), y] = [1, 2];",
            "let xs = []; ({ a: (xs[0]) } = o);",
            "let xs = []; ({ a: (xs[0])! = 2 } = o);",
            "let xs = []; [xs[0], y = ')'] = [1];",
            "let xs = []; [xs[0], y = /[/;]\\/;/] = [1];",
            "let xs = []; for (xs[0] of o) f();",
            "let xs = []; for ((xs[0]) in o) f();",
            "let xs = []; for await (xs[0] of o) f();",
            "let xs = []; for ([(xs[0])] of o) f();",
        ] {
            assert!(!ok(no), "{no}");
        }
    }
}
