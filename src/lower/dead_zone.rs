//! J105-LMX1: the temporal dead zone: whether code may read a `let`, `const` or class before its declaration has run.
//!
//! **In a function** a read that stands before the declaration in its block, or in the declaration's own value, with no
//! function made in between, always throws (`dead_local`). One in a function that may run before the declaration ends
//! (J105-LMX2: the rules of the module level, for the statements of one block, `EarlyBlock`) reads a local that starts
//! as the TDZ mark, through `_js_tdz_read`. No other local has a mark.
//!
//! **A parameter** is in its dead zone until its own default has run (`EarlyParams`): a default that reads one directly
//! throws, and one a function made in a default may read early holds the mark until then.
//!
//! **At module level** (J105-LMF4, `RunTimes`) code runs before a declaration when it stands above it, or when such
//! code names (in any position but a member name) a function or class that is bound by then: a function declaration
//! anywhere in the module, or a `const` that holds functions or a class above the declaration. What a reached one names
//! is reached too. A function that is only put in a `const` (`{ read }`, `[read]`) waits until the `const` is named, a
//! method of a class until its own name is said (`.read`, `'read'`). In an ordered import cycle a partner may call any
//! of them while this module waits, so all are reached.
//! The scan is by text: a word in a string or a comment counts, which can only make a site careful for nothing.

use std::borrow::Cow;

use super::*;

/// A piece of the module's code, which may hold others (a class its methods).
struct Unit<'p> {
    at: Span,
    /// What must be named for it to run (`None`: it runs where it stands).
    waits: Option<Wait<'p>>,
    /// A function declaration: bound before anything runs.
    hoisted: bool,
    /// The code that runs with it.
    code: Vec<Span>,
}

enum Wait<'p> {
    /// A name bound at module level.
    Name(Option<&'p str>),
    /// A member name.
    Member(&'p str),
}

/// From which source position on each piece of the module may run, and where each lexical name is bound.
#[derive(Default)]
pub(super) struct RunTimes {
    /// By start: the piece, and the position evaluation has reached when it may first run (`u32::MAX`: never,
    /// while the module evaluates).
    units: Vec<(Span, u32)>,
    /// Each module-level name but a function declaration's: the end of the declaration that binds it.
    bound: HashMap<String, u32>,
}

impl RunTimes {
    pub(super) fn of(program: &Program<'_>, src: &str, ordered_cycle: bool) -> Self {
        Self::of_statements(&program.body, src, ordered_cycle)
    }

    fn of_statements(body: &[Statement<'_>], src: &str, ordered_cycle: bool) -> Self {
        let mut bound = HashMap::new();
        for stmt in body {
            match declaration(stmt) {
                Some(Declaration::VariableDeclaration(v)) => {
                    for d in &v.declarations {
                        let mut names = Vec::new();
                        binding_names(&d.id, &mut names);
                        bound.extend(names.into_iter().map(|n| (n, d.span.end)));
                    }
                }
                Some(Declaration::ClassDeclaration(c)) => {
                    // The class's own code may name it: its inner binding is ready by then.
                    bound.extend(c.id.iter().map(|id| (id.name.to_string(), c.span.start)));
                }
                _ => {}
            }
        }
        Self::timed(units(body), bound, src, ordered_cycle)
    }

    fn timed(
        mut units: Vec<Unit<'_>>,
        bound: HashMap<String, u32>,
        src: &str,
        ordered_cycle: bool,
    ) -> Self {
        units.sort_by_key(|u| (u.at.start, std::cmp::Reverse(u.at.end)));
        let mut by_name: HashMap<&str, Vec<usize>> = HashMap::new();
        let mut by_member: HashMap<&str, Vec<usize>> = HashMap::new();
        // The earliest time of each unit found so far; the units in the order they are reached.
        let mut times = vec![u32::MAX; units.len()];
        let mut queue = BTreeSet::new();
        let ready = |u: &Unit<'_>| if u.hoisted { 0 } else { u.at.start };
        for (i, unit) in units.iter().enumerate() {
            match unit.waits {
                Some(Wait::Name(Some(name))) => by_name.entry(name).or_default().push(i),
                Some(Wait::Member(name)) => by_member.entry(name).or_default().push(i),
                Some(Wait::Name(None)) | None => {}
            }
            if unit.waits.is_none() || ordered_cycle {
                times[i] = ready(unit);
                queue.insert((times[i], i));
            }
        }
        while let Some((time, i)) = queue.pop_first() {
            for code in &units[i].code {
                for (word, member) in words(&src[code.start as usize..code.end as usize]) {
                    let word = word.as_ref();
                    // Once is enough: what is reached later is reached at no earlier time.
                    let name = (!member).then(|| by_name.remove(word)).flatten();
                    let members = by_member.remove(word);
                    for n in name.into_iter().chain(members).flatten() {
                        let at = time.max(ready(&units[n]));
                        if at < times[n] {
                            queue.remove(&(times[n], n));
                            times[n] = at;
                            queue.insert((at, n));
                        }
                    }
                }
            }
        }
        let units = units.iter().map(|u| u.at).zip(times).collect();
        Self { units, bound }
    }

    /// Whether the code at `pos` may run before the module-level `name` is bound.
    pub(super) fn before(&self, name: &str, pos: u32) -> bool {
        let Some(bound) = self.bound.get(name) else {
            return false;
        };
        // The innermost piece that holds `pos`: the last to start of those that do.
        let started = self.units.partition_point(|(at, _)| at.start <= pos);
        self.units[..started]
            .iter()
            .rev()
            .find(|(at, _)| pos < at.end)
            .is_some_and(|(_, time)| time < bound)
    }
}

/// A block of a function being lowered, one of whose functions may read a declaration of the block before it has run.
pub(super) struct EarlyBlock {
    at: Span,
    scope: usize,
    times: RunTimes,
    /// The Python locals that start as the TDZ mark.
    marks: BTreeSet<String>,
}

/// The parameters whose defaults are being lowered.
pub(super) struct EarlyParams {
    at: Span,
    scope: usize,
    times: RunTimes,
    /// The parameters a function read early while the default at hand was lowered.
    asked: BTreeSet<String>,
    /// Each parameter that holds the mark, with the local its argument waits in.
    held: Vec<(String, String)>,
    /// The parameters that take an argument in a local of their own name (a pattern's names have none).
    named: Vec<String>,
}

impl EarlyParams {
    /// `None` when no default names a parameter bound after it, or itself.
    fn of(params: &FormalParameters<'_>, scope: usize, src: &str) -> Option<Self> {
        let mut early = false;
        let mut after: Vec<&str> = match params.rest.as_ref().map(|r| &r.rest.argument) {
            Some(BindingPattern::BindingIdentifier(id)) => vec![id.name.as_str()],
            _ => Vec::new(),
        };
        for p in params.items.iter().rev() {
            if let BindingPattern::BindingIdentifier(id) = &p.pattern {
                after.push(id.name.as_str());
            }
            let at = match (&p.pattern, &p.initializer) {
                (BindingPattern::BindingIdentifier(_), Some(init)) if !strip(init).is_literal() => {
                    Some(init.span())
                }
                (BindingPattern::BindingIdentifier(_), _) => None,
                // The defaults in it, and its own.
                _ => Some(p.span),
            };
            if let Some(at) = at {
                early |= words(&src[at.start as usize..at.end as usize])
                    .any(|(w, member)| !member && after.contains(&w.as_ref()));
            }
        }
        if !early {
            return None;
        }
        let mut bound = HashMap::new();
        let mut units = Vec::new();
        let named = after.into_iter().map(str::to_string).collect();
        for p in &params.items {
            if let BindingPattern::BindingIdentifier(id) = &p.pattern {
                bound.insert(id.name.to_string(), p.span.end);
                if let Some(init) = &p.initializer {
                    units.push(Unit {
                        waits: Some(Wait::Name(Some(id.name.as_str()))),
                        ..in_place(p.span)
                    });
                    value(init, &mut units);
                }
            } else {
                units.push(in_place(p.span));
                pattern_bounds(&p.pattern, &mut bound);
            }
        }
        if let Some(rest) = &params.rest
            && let BindingPattern::BindingIdentifier(id) = &rest.rest.argument
        {
            bound.insert(id.name.to_string(), rest.span.end);
        }
        Some(Self {
            at: params.span,
            scope,
            times: RunTimes::timed(units, bound, src, false),
            asked: BTreeSet::new(),
            held: Vec::new(),
            named,
        })
    }
}

impl Lowerer<'_> {
    /// Before the statements of a block of a function are lowered: whether one was opened (`leave_early_block`).
    pub(super) fn enter_early_block(&mut self, stmts: &[Statement<'_>]) -> bool {
        let (Some(first), Some(last)) = (stmts.first(), stmts.last()) else {
            return false;
        };
        if self.scopes.is_empty() || !names_early(stmts, self.src) {
            return false;
        }
        self.early_blocks.push(EarlyBlock {
            at: Span::new(first.span().start, last.span().end),
            scope: self.scopes.len() - 1,
            times: RunTimes::of_statements(stmts, self.src, false),
            marks: BTreeSet::new(),
        });
        true
    }

    /// The lines that start the block's marked locals.
    pub(super) fn leave_early_block(&mut self, indent: usize) -> Vec<String> {
        let block = self.early_blocks.pop().expect("entered");
        block
            .marks
            .iter()
            .map(|py| format!("{}{py} = _JS_TDZ_MARK", pad(indent)))
            .collect()
    }

    /// The local `name` of the scope `at`, read at `pos` in a function that may run before the declaration it reaches:
    /// the local is marked, and the read asks for the mark.
    pub(super) fn early_read(&mut self, name: &str, at: usize, pos: u32) -> bool {
        if self.early_blocks.is_empty() && self.early_params.is_empty()
            || self.made_since(at).next().is_none()
        {
            return false;
        }
        let holds = |span: &Span| span.start <= pos && pos < span.end;
        if let Some(params) = self
            .early_params
            .iter_mut()
            .rfind(|p| p.scope == at && holds(&p.at))
        {
            let early = params.times.before(name, pos);
            if early {
                params.asked.insert(name.to_string());
            }
            return early;
        }
        let Some(start) = self.lexical_site(name, at, pos).map(|site| site.start) else {
            return false;
        };
        let py = self.local_py(name);
        let Some(block) = self
            .early_blocks
            .iter_mut()
            .rfind(|b| b.scope == at && start <= b.at.start && b.times.bound.contains_key(name))
        else {
            return false;
        };
        let early = holds(&block.at) && block.times.before(name, pos);
        if early {
            block.marks.insert(py);
        }
        early
    }

    /// The read that throws where the assignment at `pos` finds the local `name` in its dead zone, for one that stands
    /// in a function `early_read` tells of.
    pub(super) fn early_check(&mut self, name: &str, pos: u32) -> Option<String> {
        let at = self.scope_of(name, pos)?;
        self.early_read(name, at, pos)
            .then(|| format!("_js_tdz_read({}, {})", self.local_py(name), py_str(name)))
    }

    /// A parameter read by a default at `pos`, directly, before its own default has run.
    pub(super) fn dead_param(&self, name: &str, at: usize, pos: u32) -> bool {
        self.early_params
            .iter()
            .rfind(|p| p.scope == at && p.at.start <= pos && pos < p.at.end)
            .is_some_and(|p| p.times.before(name, pos))
            && self.made_since(at).next().is_none()
    }

    /// `name` is a parameter of `params` whose early reads are watched while their defaults are lowered.
    pub(super) fn early_param(&self, name: &str, params: &FormalParameters<'_>) -> bool {
        self.early_params
            .last()
            .is_some_and(|p| p.at == params.span && p.named.iter().any(|n| n == name))
    }

    pub(super) fn enter_early_params(&mut self, params: &FormalParameters<'_>) -> bool {
        let early = EarlyParams::of(params, self.scopes.len() - 1, self.src);
        let entered = early.is_some();
        self.early_params.extend(early);
        entered
    }

    /// The local that holds the argument of the parameter `name`, which holds the mark.
    pub(super) fn held_param(&self, name: &str) -> Option<String> {
        let held = &self.early_params.last()?.held;
        held.iter()
            .find(|(n, _)| n == name)
            .map(|(_, temp)| temp.clone())
    }

    /// The parameter `name` is bound next: its argument back in its local, where the mark was.
    pub(super) fn bind_early_param(&mut self, name: &str, indent: usize, out: &mut Vec<String>) {
        let Some(params) = self.early_params.last_mut() else {
            return;
        };
        let Some(i) = params.held.iter().position(|(n, _)| n == name) else {
            return;
        };
        let (_, temp) = params.held.remove(i);
        out.push(format!("{}{} = {temp}", pad(indent), self.local_py(name)));
    }

    /// The default of `own` is lowered: the lines that mark the later parameters a function in it may read, which go
    /// before its test, and the one that marks `own`, which goes under it.
    pub(super) fn mark_early_params(
        &mut self,
        own: &str,
        indent: usize,
    ) -> (Vec<String>, Vec<String>) {
        let (mut before, mut under) = (Vec::new(), Vec::new());
        let Some(asked) = self
            .early_params
            .last_mut()
            .map(|p| std::mem::take(&mut p.asked))
        else {
            return (before, under);
        };
        for name in asked {
            let py = self.local_py(&name);
            if name == own {
                under.push(format!("{}{py} = _JS_TDZ_MARK", pad(indent + 1)));
                continue;
            }
            let params = self.early_params.last_mut().expect("asked");
            if params.held.iter().any(|(n, _)| *n == name) {
                continue;
            }
            let temp = format!("_js_arg{}", self.tmp);
            self.tmp += 1;
            if params.named.contains(&name) {
                before.push(format!("{}{temp} = {py}", pad(indent)));
                params.held.push((name, temp));
            }
            before.push(format!("{}{py} = _JS_TDZ_MARK", pad(indent)));
        }
        (before, under)
    }

    /// Every default has run: a parameter that has none (the rest) gets its argument back.
    pub(super) fn leave_early_params(&mut self, indent: usize, out: &mut Vec<String>) {
        let names = self.early_params.last().expect("entered").held.clone();
        for (name, _) in names {
            self.bind_early_param(&name, indent, out);
        }
        self.early_params.pop();
    }

    /// The binding of `name` in the scope `at`, read at `pos` directly (no function made in between, which may run
    /// later), is in its dead zone: Node's ReferenceError.
    pub(super) fn dead_local(&self, name: &str, at: usize, pos: u32) -> bool {
        self.lexical_site(name, at, pos).is_some_and(|site| {
            (pos < site.at || site.holds(pos)) && self.made_since(at).next().is_none()
        })
    }

    /// Where each function made since the scope `at` was opened, and still open here, starts.
    fn made_since(&self, at: usize) -> impl Iterator<Item = u32> {
        let defs = self.def_frames.iter().filter(move |f| at < f.scope);
        let lambdas = self.lambda_caps.iter().zip(&self.lambda_start);
        defs.map(|f| f.start)
            .chain(lambdas.filter_map(move |((opened, _), start)| start.filter(|_| at < *opened)))
    }

    /// The `let` / `const` / class declaration of the scope `at` that `name` at `pos` reaches.
    fn lexical_site(&self, name: &str, at: usize, pos: u32) -> Option<&DeclSite> {
        if self.scope_vars.get(at)?.iter().any(|v| v == name) {
            return None;
        }
        DeclSite::resolve(self.scope_all_sites.get(at)?.get(name)?, pos)
    }

    /// Reading the name `name` at `pos` may throw: it may be in its dead zone there.
    fn may_be_dead(&self, name: &str, pos: u32) -> bool {
        if let Some(at) = self.scope_of(name, pos) {
            return self.lexical_site(name, at, pos).is_some_and(|site| {
                pos < site.at
                    || site.holds(pos)
                    || self.made_since(at).any(|start| start < site.decl_end)
            });
        }
        // A `var` is `undefined` from the start.
        !self.module_vars.iter().any(|v| v == name) && self.run_times.before(name, pos)
            // An import is bound where the cycle's imports are, which a partner may run before.
            || self.ctx.ordered_cycle && self.import_sources.contains_key(name)
    }

    /// No name `e` reads can be in its dead zone (by its text, where it is not a name, a literal or an operator of
    /// two: an object's key then counts as a name).
    pub(super) fn settled(&self, e: &Expression<'_>) -> bool {
        match strip(e) {
            Expression::Identifier(id) => !self.may_be_dead(id.name.as_str(), id.span.start),
            Expression::BinaryExpression(b) => self.settled(&b.left) && self.settled(&b.right),
            e if e.is_literal() => true,
            e => !words(self.text(e.span()))
                .any(|(w, member)| !member && self.may_be_dead(&w, e.span().start)),
        }
    }

    /// J105-LMF4: a read of the module-level name `name` at `pos`: a `const` or class it may meet in the dead zone is
    /// put in the module's `_JS_TDZ_NAMES`, so that Python's `NameError` there is Node's `ReferenceError` (a `let` is
    /// found by `tdz_names`).
    pub(super) fn note_early_read(&mut self, name: &str, pos: u32) {
        if !self.module_lets.contains(name) && self.run_times.before(name, pos) {
            self.early_reads.insert(name.to_string());
        }
    }
}

/// Where each name of a parameter's pattern is bound: after its own default.
fn pattern_bounds(pattern: &BindingPattern<'_>, bound: &mut HashMap<String, u32>) {
    match pattern {
        BindingPattern::BindingIdentifier(id) => {
            bound.insert(id.name.to_string(), id.span.end);
        }
        BindingPattern::AssignmentPattern(d) => {
            pattern_bounds(&d.left, bound);
            if let BindingPattern::BindingIdentifier(id) = &d.left {
                bound.insert(id.name.to_string(), d.span.end);
            }
        }
        BindingPattern::ArrayPattern(a) => {
            let elements = a.elements.iter().flatten();
            elements.for_each(|e| pattern_bounds(e, bound));
            a.rest
                .iter()
                .for_each(|r| pattern_bounds(&r.argument, bound));
        }
        BindingPattern::ObjectPattern(o) => {
            o.properties
                .iter()
                .for_each(|p| pattern_bounds(&p.value, bound));
            o.rest
                .iter()
                .for_each(|r| pattern_bounds(&r.argument, bound));
        }
    }
}

/// A `let`, `const` or class of `stmts` is named before its declaration ends, or in a function declaration, which is
/// bound before all of them.
fn names_early(stmts: &[Statement<'_>], src: &str) -> bool {
    let mut declared = Vec::new();
    for stmt in stmts {
        match stmt {
            Statement::VariableDeclaration(v) if v.kind != VariableDeclarationKind::Var => {
                for d in &v.declarations {
                    let mut ids = Vec::new();
                    binding_ids(&d.id, &mut ids);
                    declared.extend(ids.into_iter().map(|(at, name)| (name, at, d.span.end)));
                }
            }
            Statement::ClassDeclaration(c) => {
                let id = c.id.iter();
                declared.extend(id.map(|id| (id.name.to_string(), id.span.start, c.span.start)));
            }
            _ => {}
        }
    }
    let Some(last) = declared.iter().map(|(_, _, end)| *end).max() else {
        return false;
    };
    // By name: where each declaration of it stands and ends.
    let mut by_name: HashMap<&str, Vec<(u32, u32)>> = HashMap::new();
    for (name, id, end) in &declared {
        by_name.entry(name).or_default().push((*id, *end));
    }
    let names = |at: Span, hoisted: bool| {
        let text = &src[at.start as usize..at.end as usize];
        words(text).any(|(word, member)| {
            !member
                && by_name.get(&*word).is_some_and(|found| {
                    // Where the word starts (an escaped one has no place in `text`: it counts).
                    let here = match &word {
                        Cow::Borrowed(w) => {
                            at.start + (w.as_ptr() as usize - text.as_ptr() as usize) as u32
                        }
                        Cow::Owned(_) => 0,
                    };
                    found
                        .iter()
                        .any(|(id, end)| here != *id && (hoisted || here < *end))
                })
        })
    };
    stmts.iter().any(|s| {
        let at = s.span();
        match s {
            Statement::FunctionDeclaration(_) => names(at, true),
            _ => at.start < last && names(at, false),
        }
    })
}

/// The words of `text`, each with whether it is a member name (`.w`), as JS reads them: an identifier may be spelled
/// with escapes (`\u0066()` calls `f`).
fn words(text: &str) -> impl Iterator<Item = (Cow<'_, str>, bool)> {
    words_at(text).map(|(_, _, word, member)| (word, member))
}

/// `words`, each with where it starts and ends.
pub(super) fn words_at(text: &str) -> impl Iterator<Item = (usize, usize, Cow<'_, str>, bool)> {
    let ident = |c: char| c.is_alphanumeric() || c == '_' || c == '$' || !c.is_ascii();
    let mut at = 0;
    std::iter::from_fn(move || {
        loop {
            let start = at + text[at..].find(|c| ident(c) || c == '\\')?;
            at = start;
            let mut spelled: Option<String> = None;
            loop {
                let rest = &text[at..];
                let len = rest.find(|c| !ident(c)).unwrap_or(rest.len());
                if let Some(spelled) = &mut spelled {
                    spelled.push_str(&rest[..len]);
                }
                at += len;
                let Some((c, len)) = escape(&text[at..]) else {
                    break;
                };
                spelled
                    .get_or_insert_with(|| text[start..at].to_string())
                    .push(c);
                at += len;
            }
            if at == start {
                // A backslash that spells no letter.
                at += 1;
                continue;
            }
            let before = &text[..start];
            let member = before.ends_with('.') && !before.ends_with("...");
            let word = spelled.map_or(Cow::Borrowed(&text[start..at]), Cow::Owned);
            return Some((start, at, word, member));
        }
    })
}

/// The character `\uXXXX` or `\u{X}` at the start of `text` spells, and the escape's length.
fn escape(text: &str) -> Option<(char, usize)> {
    let digits = text.strip_prefix("\\u")?;
    let (hex, len) = match digits.strip_prefix('{') {
        Some(braced) => {
            let end = braced.find('}')?;
            (&braced[..end], end + 4)
        }
        None => (digits.get(..4)?, 6),
    };
    Some((char::from_u32(u32::from_str_radix(hex, 16).ok()?)?, len))
}

fn declaration<'p, 'a>(stmt: &'p Statement<'a>) -> Option<&'p Declaration<'a>> {
    match stmt {
        Statement::ExportDeclaration(e) => Some(&e.declaration),
        _ => stmt.as_declaration(),
    }
}

fn units<'p>(body: &'p [Statement<'_>]) -> Vec<Unit<'p>> {
    let mut out = Vec::new();
    for stmt in body {
        match (declaration(stmt), stmt) {
            (Some(Declaration::VariableDeclaration(v)), _) => {
                v.declarations.iter().for_each(|d| variable(d, &mut out));
            }
            (Some(Declaration::FunctionDeclaration(f)), _) => out.push(function(f)),
            (Some(Declaration::ClassDeclaration(c)), _) => class(c, &mut out),
            (
                Some(
                    Declaration::TSTypeAliasDeclaration(_) | Declaration::TSInterfaceDeclaration(_),
                ),
                _,
            )
            | (
                None,
                Statement::ImportDeclaration(_)
                | Statement::ExportNamedDeclaration(_)
                | Statement::ExportFromDeclaration(_)
                | Statement::ExportAllDeclaration(_),
            ) => {}
            (None, Statement::ExportDefaultDeclaration(e)) => match &e.declaration {
                ExportDefaultDeclarationKind::FunctionDeclaration(f) => out.push(function(f)),
                ExportDefaultDeclarationKind::ClassDeclaration(c) => class(c, &mut out),
                _ => out.push(in_place(stmt.span())),
            },
            _ => out.push(in_place(stmt.span())),
        }
    }
    out
}

/// Code that runs where it stands.
fn in_place<'p>(at: Span) -> Unit<'p> {
    Unit {
        at,
        waits: None,
        hoisted: false,
        code: vec![at],
    }
}

fn function<'p>(f: &'p Function<'_>) -> Unit<'p> {
    Unit {
        waits: Some(Wait::Name(f.id.as_ref().map(|id| id.name.as_str()))),
        hoisted: true,
        ..in_place(f.span)
    }
}

/// The code of one declarator: what its value runs where it stands, and the functions it holds, which wait for the
/// name.
fn variable<'p>(d: &'p VariableDeclarator<'_>, out: &mut Vec<Unit<'p>>) {
    let Some(init) = &d.init else {
        return;
    };
    let BindingPattern::BindingIdentifier(id) = &d.id else {
        return out.push(in_place(d.span));
    };
    if strip(init).is_literal() {
        return;
    }
    out.push(Unit {
        waits: Some(Wait::Name(Some(id.name.as_str()))),
        ..in_place(d.span)
    });
    value(init, out);
}

/// What evaluating `e` runs. A name put in an array or an object is read, and what it is bound to is not run.
fn value(e: &Expression<'_>, out: &mut Vec<Unit<'_>>) {
    let mut argument = |a: &Argument<'_>| match a.as_expression().map(strip) {
        Some(e) if e.is_literal() => {}
        _ => out.push(in_place(a.span())),
    };
    match strip(e) {
        Expression::ArrowFunctionExpression(_) | Expression::FunctionExpression(_) => {}
        e if e.is_literal() => {}
        Expression::Identifier(id) => out.push(Unit {
            code: Vec::new(),
            ..in_place(id.span)
        }),
        Expression::ArrayExpression(a) => {
            for element in &a.elements {
                match element.as_expression() {
                    Some(e) => value(e, out),
                    None => out.push(in_place(element.span())),
                }
            }
        }
        Expression::ObjectExpression(o) => {
            for property in &o.properties {
                match property {
                    ObjectPropertyKind::ObjectProperty(p) if !p.computed => value(&p.value, out),
                    _ => out.push(in_place(property.span())),
                }
            }
        }
        Expression::CallExpression(c) => {
            c.arguments.iter().for_each(&mut argument);
            match strip(&c.callee) {
                // A method of the array itself, which may call an element.
                Expression::StaticMemberExpression(m)
                    if let Expression::ArrayExpression(a) = strip(&m.object) =>
                {
                    for element in &a.elements {
                        if !element
                            .as_expression()
                            .is_some_and(|e| strip(e).is_literal())
                        {
                            out.push(in_place(element.span()));
                        }
                    }
                }
                callee => out.push(in_place(callee.span())),
            }
        }
        Expression::NewExpression(n) => {
            n.arguments.iter().for_each(&mut argument);
            out.push(in_place(n.callee.span()));
        }
        Expression::BinaryExpression(b) => {
            for side in [&b.left, &b.right] {
                match strip(side) {
                    side @ Expression::BinaryExpression(_) => value(side, out),
                    side if side.is_literal() => {}
                    side => out.push(in_place(side.span())),
                }
            }
        }
        e => out.push(in_place(e.span())),
    }
}

/// A class waits for its name; when some of it runs where it stands (a static member's value or block, a computed key,
/// a decorator, a computed superclass), all of it does. A method waits for its own name, but for one JS calls unasked.
fn class<'p>(c: &'p Class<'_>, out: &mut Vec<Unit<'p>>) {
    let quiet = c.decorators.is_empty()
        && c.heritage
            .as_ref()
            .is_none_or(|h| matches!(strip(&h.expression), Expression::Identifier(_)))
        && c.body.body.iter().all(|m| match m {
            ClassElement::MethodDefinition(m) => !m.computed && m.decorators.is_empty(),
            ClassElement::PropertyDefinition(p) => {
                !p.computed && p.decorators.is_empty() && !(p.r#static && p.value.is_some())
            }
            ClassElement::TSIndexSignature(_) => true,
            _ => false,
        });
    if !quiet {
        return out.push(in_place(c.span));
    }
    // A superclass is read, not run, where the class stands.
    out.extend(c.heritage.iter().map(|h| Unit {
        code: Vec::new(),
        ..in_place(h.expression.span())
    }));
    let mut code = Vec::new();
    let mut from = c.span.start;
    for member in &c.body.body {
        if let ClassElement::MethodDefinition(m) = member
            && let Some(name) = method_name(&m.key)
        {
            out.push(Unit {
                waits: Some(Wait::Member(name)),
                ..in_place(m.span)
            });
            code.push(Span::new(from, m.span.start));
            from = m.span.end;
        }
    }
    code.push(Span::new(from, c.span.end));
    out.push(Unit {
        waits: Some(Wait::Name(c.id.as_ref().map(|id| id.name.as_str()))),
        code,
        ..in_place(c.span)
    });
}

/// The name a method is called by; `None` for one that runs without it (a constructor, a conversion, a protocol).
fn method_name<'p>(key: &'p PropertyKey<'_>) -> Option<&'p str> {
    let name = match key {
        PropertyKey::StaticIdentifier(id) => id.name.as_str(),
        PropertyKey::PrivateIdentifier(id) => id.name.as_str(),
        _ => return None,
    };
    let unasked = matches!(
        name,
        "constructor" | "toString" | "valueOf" | "toJSON" | "then" | "next" | "return" | "throw"
    );
    (!unasked).then_some(name)
}

#[cfg(test)]
mod tests {
    use super::words;

    #[test]
    fn words_are_the_names_a_text_may_read() {
        for (text, want) in [
            ("f(a.b, ...c)", vec!["f", "a", "c"]),
            ("\\u0066(x\\u{79}z.k)", vec!["f", "xyz"]),
            ("'\\ud800' + \"\\n\"", vec!["ud800", "n"]),
            (
                "[1.5, $a_1, \u{e9}t\u{e9}]",
                vec!["1", "$a_1", "\u{e9}t\u{e9}"],
            ),
            ("\\", vec![]),
        ] {
            let read: Vec<_> = words(text).filter(|w| !w.1).map(|w| w.0).collect();
            assert_eq!(read, want, "{text}");
        }
    }
}
