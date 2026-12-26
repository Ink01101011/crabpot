//! destructuring declarations and assignments (split out of `src/lower.rs` by J105-LS; no logic changed).

use super::*;

/// J105-GF2: V8's text of what an object pattern parameter with a default takes apart, whatever the default is.
const PARAM_WITH_DEFAULT: &str = "(intermediate value)(intermediate value)(intermediate value)";

impl<'s> Lowerer<'s> {
    // ---------------------------------------------------------------- J86: destructuring

    /// `const [a, , b] = e`: through the iterator (`_js_destructure`), so a string gives code points,
    /// a short array reads `undefined`, and `null` is a TypeError.
    pub(super) fn array_pattern_decl(
        &mut self,
        a: &ArrayPattern<'_>,
        source: PatternSource<'_, '_>,
        span: Span,
        indent: usize,
        out: &mut Vec<String>,
    ) {
        let init = match source {
            PatternSource::Init(Some(init)) => Some(init),
            PatternSource::Init(None) => {
                self.refuse(span, "destructuring declaration without initializer");
                return;
            }
            PatternSource::Param(..) | PatternSource::ForOf(..) | PatternSource::Nested(..) => None,
        };
        if init.is_some_and(calls_a_choice) {
            self.refuse(span, CHOICE_ITERATED_REFUSAL);
            return;
        }
        // J105-SC1: `...rest` binds a new array of the items the iteration has left.
        // J105-SCX (SCR m1): a rest that is a pattern (`[a, ...[b, c]]`) destructures that array.
        let rest = match &a.rest {
            None => None,
            Some(r) => match &r.argument {
                BindingPattern::BindingIdentifier(id) => Some(id.as_ref()),
                BindingPattern::ArrayPattern(_) | BindingPattern::ObjectPattern(_) => None,
                other => {
                    self.refuse(other.span(), "array destructuring rest that is a pattern");
                    return;
                }
            },
        };
        let rest_pattern = a.rest.as_ref().map(|r| &r.argument).filter(|r| {
            matches!(
                r,
                BindingPattern::ArrayPattern(_) | BindingPattern::ObjectPattern(_)
            )
        });
        // J105-SC1: an element with a default or a nested pattern is stepped one element at a
        // time (`array_pattern_steps`).
        if rest_pattern.is_some()
            || a.elements
                .iter()
                .flatten()
                .any(|e| !matches!(e, BindingPattern::BindingIdentifier(_)))
        {
            self.array_pattern_steps(a, rest, rest_pattern, init, source, indent, out);
            return;
        }
        // J103-U5: each element of a declared tuple is declared its element type.
        if let Some(tuple) = init.and_then(|init| self.decl_of(init).tuple) {
            for (element, decl) in a.elements.iter().zip(tuple) {
                if let Some(BindingPattern::BindingIdentifier(id)) = element {
                    self.declare_decl(id, decl);
                }
            }
        }
        let mut names = Vec::new();
        for element in &a.elements {
            match element {
                Some(BindingPattern::BindingIdentifier(id)) => {
                    names.push(self.pattern_py(id.name.as_str()))
                }
                // J105-SCX (EXR B2): a hole binds the compiler's own name (`_` may be a source
                // binding's Python spelling).
                None => names.push(if self.is_local("_") { "_js_hole" } else { "_" }.to_string()),
                Some(_) => unreachable!("array_pattern_steps lowers every other element"),
            }
        }
        if let Some(id) = rest {
            names.push(self.pattern_py(id.name.as_str()));
        }
        // J105-SCX (SCR m1): a pattern that binds nothing (`[]`, `[, ,]`) still opens the
        // iteration (V8's TypeError for a value that does not iterate), steps it and closes it.
        if names.iter().all(|n| n == "_js_hole" || n == "_") {
            self.array_pattern_steps(a, None, None, init, source, indent, out);
            return;
        }
        let sources: Vec<Option<&str>> = a
            .elements
            .iter()
            .map(|e| match e {
                Some(BindingPattern::BindingIdentifier(id)) => Some(id.name.as_str()),
                _ => None,
            })
            .collect();
        let count = a.elements.len();
        let rest_arg = if rest.is_some() { ", rest=True" } else { "" };
        // J105-GY5: a module-level binding or a `var` is written once its value is whole (`hold`).
        let mut held = Vec::new();
        if self.pattern_hold != Hold::No {
            for name in names.iter_mut().filter(|n| *n != "_js_hole" && *n != "_") {
                let slot = self.pattern_slot();
                held.push((std::mem::replace(name, slot.clone()), slot));
            }
        }
        let line = match (init, source) {
            (Some(init), _) => {
                self.iterates(init);
                let value = self.pattern_expr(init);
                // J105-CFX (CFR r32): V8 names a bare-name initializer (or a call of one) in its
                // TypeError when the value does not iterate; any other form by the value's kind.
                let text = if value.is_list || value.is_str || value.is_map {
                    None
                } else {
                    pattern_init_text(init)
                };
                self.destructured_rest(&names, &sources, value, text, rest.is_some())
            }
            (None, PatternSource::Param(temp, after_object, said)) => {
                for source in sources.iter().flatten() {
                    self.bind(source, Fact::default());
                }
                format!(
                    "{} = _js_destructure_param({temp}, {count}, {}{rest_arg}{})",
                    unpack_target(&names),
                    if after_object { "True" } else { "False" },
                    said_arg(said)
                )
            }
            // J105-SC1: an array pattern nested in an array pattern: worded by the value's kind;
            // in an object pattern V8 words a non-iterable as `Nest` says (J105-SCX).
            (None, PatternSource::Nested(temp, nest)) => {
                for source in sources.iter().flatten() {
                    self.bind(source, Fact::default());
                }
                match nest {
                    Nest::Kind if rest.is_some() => format!(
                        "{} = _js_destructure_rest({temp}, {count})",
                        unpack_target(&names)
                    ),
                    Nest::Kind => format!(
                        "{} = _js_destructure({temp}, {count})",
                        unpack_target(&names)
                    ),
                    _ => format!(
                        "{} = _js_destructure_nested({temp}, {count}{rest_arg}{})",
                        unpack_target(&names),
                        nest.args()
                    ),
                }
            }
            (None, PatternSource::Init(_)) => unreachable!("an initializer is the Some arm"),
            (None, PatternSource::ForOf(..)) => unreachable!("a for-of item is an object pattern"),
        };
        out.push(format!("{}{line}", pad(indent)));
        for (name, slot) in held {
            out.push(format!("{}{name} = {slot}", pad(indent)));
        }
        if let Some(id) = rest {
            self.bind(id.name.as_str(), Fact::list());
        }
    }

    /// J105-SC1: an array pattern with a default or a nested pattern among its elements: one
    /// `step` per element (`_JsPatternIter`), each element's default (only for `undefined`) and
    /// nested pattern done before the next step, as V8 interleaves them; then the rest, or V8's
    /// IteratorClose, which also runs when a default or a nested pattern throws.
    #[allow(clippy::too_many_arguments)]
    fn array_pattern_steps(
        &mut self,
        a: &ArrayPattern<'_>,
        rest: Option<&BindingIdentifier<'_>>,
        rest_pattern: Option<&BindingPattern<'_>>,
        init: Option<&Expression<'_>>,
        source: PatternSource<'_, '_>,
        indent: usize,
        out: &mut Vec<String>,
    ) {
        let p = pad(indent);
        let it = format!("_js_it{}", self.tmp);
        self.tmp += 1;
        let open = match (init, source) {
            (Some(init), _) => {
                self.iterates(init);
                let value = self.pattern_expr(init);
                let text = if value.is_list || value.is_str || value.is_map {
                    None
                } else {
                    pattern_init_text(init)
                };
                match text {
                    None => format!("_js_destructure_open({})", value.code),
                    Some((text, call)) => format!(
                        "_js_destructure_open({}, {}{})",
                        value.code,
                        py_str(&text),
                        if call { ", True" } else { "" }
                    ),
                }
            }
            (None, PatternSource::Param(temp, after_object, said)) => format!(
                "_js_destructure_open({temp}, param={}{})",
                if after_object { "True" } else { "False" },
                said_arg(said)
            ),
            (None, PatternSource::Nested(temp, Nest::Kind)) => {
                format!("_js_destructure_open({temp})")
            }
            (None, PatternSource::Nested(temp, nest)) => {
                format!("_js_destructure_open({temp}, nested=True{})", nest.args())
            }
            (None, PatternSource::Init(_) | PatternSource::ForOf(..)) => {
                self.refuse(a.span, "nested or defaulted destructuring");
                return;
            }
        };
        out.push(format!("{p}{it} = {open}"));
        out.push(format!("{p}try:"));
        let inner = indent + 1;
        let q = pad(inner);
        for element in &a.elements {
            let Some(element) = element else {
                out.push(format!("{q}{it}.step()"));
                continue;
            };
            let (target, default) = match element {
                BindingPattern::AssignmentPattern(d) => (&d.left, Some(&d.right)),
                other => (other, None),
            };
            let slot = match target {
                BindingPattern::BindingIdentifier(id)
                    if default.is_none() || self.pattern_hold == Hold::No =>
                {
                    self.pattern_py(id.name.as_str())
                }
                BindingPattern::BindingIdentifier(_)
                | BindingPattern::ObjectPattern(_)
                | BindingPattern::ArrayPattern(_) => self.pattern_slot(),
                BindingPattern::AssignmentPattern(_) => {
                    self.refuse(target.span(), "nested or defaulted destructuring");
                    return;
                }
            };
            out.push(format!("{q}{slot} = {it}.step()"));
            if let Some(default) = default {
                if !self.pattern_default(element.span(), target, default, &slot, inner, out) {
                    return;
                }
                self.nested_default_guard(target, default, &slot, inner, out);
            }
            match target {
                BindingPattern::BindingIdentifier(id) => {
                    let name = self.pattern_py(id.name.as_str());
                    if name != slot {
                        out.push(format!("{q}{name} = {slot}"));
                    }
                    self.bind(id.name.as_str(), Fact::default())
                }
                BindingPattern::ObjectPattern(o) => {
                    if default.is_none() {
                        self.nested_guard(o, Nest::Deep, &slot, None, inner, out);
                    }
                    let nested = PatternSource::Nested(&slot, Nest::Deep);
                    self.object_pattern_decl(o, nested, o.span, inner, out);
                }
                BindingPattern::ArrayPattern(n) => self.array_pattern_decl(
                    n,
                    PatternSource::Nested(&slot, Nest::Kind),
                    n.span,
                    inner,
                    out,
                ),
                BindingPattern::AssignmentPattern(_) => {}
            }
        }
        match (rest, rest_pattern) {
            (Some(id), _) => {
                let py = self.pattern_py(id.name.as_str());
                out.push(format!("{q}{py} = {it}.rest()"));
                self.bind(id.name.as_str(), Fact::list());
            }
            // J105-SCX (SCR m1): the rest's new array, destructured by the pattern (an array
            // always iterates, and has every property a pattern reads).
            (None, Some(pattern)) => {
                let tmp = format!("_js_obj{}", self.tmp);
                self.tmp += 1;
                out.push(format!("{q}{tmp} = {it}.rest()"));
                match pattern {
                    BindingPattern::ArrayPattern(n) => self.array_pattern_decl(
                        n,
                        PatternSource::Nested(&tmp, Nest::Kind),
                        n.span,
                        inner,
                        out,
                    ),
                    BindingPattern::ObjectPattern(o) => self.object_pattern_decl(
                        o,
                        PatternSource::Nested(&tmp, Nest::Kind),
                        o.span,
                        inner,
                        out,
                    ),
                    _ => unreachable!("rest_pattern is an array or object pattern"),
                }
            }
            (None, None) => out.push(format!("{q}{it}.close()")),
        }
        out.push(format!("{p}except BaseException:"));
        out.push(format!("{q}{it}.close()"));
        out.push(format!("{q}raise"));
    }

    /// J105-SC1: `slot = d` when `slot` read `undefined` (not `null`), as a pattern's default is
    /// applied. A default that names a binding its declaration binds at or after this element
    /// reads it in its TDZ (a ReferenceError in JS; Python would read whatever the local held):
    /// refused. False when refused.
    fn pattern_default(
        &mut self,
        at: Span,
        target: &BindingPattern<'_>,
        default: &Expression<'_>,
        slot: &str,
        indent: usize,
        out: &mut Vec<String>,
    ) -> bool {
        let text = self.text(default.span()).to_string();
        let mut ids = Vec::new();
        binding_ids(target, &mut ids);
        let later = self.pattern_hold != Hold::Var
            && self
                .pattern_ids
                .iter()
                .filter(|(pos, _)| *pos >= at.start)
                .chain(ids.iter())
                .any(|(_, name)| reads_ident(&text, name));
        if later {
            self.refuse(at, "destructuring default that names its own binding");
            return false;
        }
        let value = self.pattern_expr(default);
        out.push(format!("{}if {slot} is _JS_UNDEFINED:", pad(indent)));
        out.push(format!("{}{slot} = {}", pad(indent + 1), value.code));
        true
    }

    /// J105-SCX (SCR B3): a nested object pattern with a default, whose value (after the default)
    /// is `null` / `undefined`: V8 words its TypeError with the default's source as it prints it
    /// (`Cannot destructure property 'b' of '{}' as it is null.`; `v8_render`, else a run-time
    /// refusal) and the first property (none when the pattern has none, or its first key is
    /// computed). With a default on the first property V8 words it as a property read, which
    /// `_js_get` raises. A nested array pattern after a default is worded by the value's kind.
    fn nested_default_guard(
        &mut self,
        target: &BindingPattern<'_>,
        default: &Expression<'_>,
        slot: &str,
        indent: usize,
        out: &mut Vec<String>,
    ) {
        let BindingPattern::ObjectPattern(o) = target else {
            return;
        };
        let FirstKey::Key(key) = first_key(o) else {
            return;
        };
        let text = v8_render(default).map_or_else(|| "None".to_string(), |t| py_str(&t));
        out.push(format!(
            "{}_js_destructure_guard({slot}, {text}, {key})",
            pad(indent)
        ));
    }

    /// J105-SCX (SCR m1): a nested object pattern without a default that reads no named property first: an empty one
    /// (`{ a: {} }`), J105-GY2: a computed first key, a rest alone. V8 throws for `null` / `undefined` worded with
    /// the enclosing declaration's initializer and the property (`Cannot destructure property 'a' of 'src' as it is
    /// undefined.`), in a parameter with the value's kind; deeper, in an array pattern and for a rest alone, as a
    /// property read with no property. A source the subset does not print is a run-time refusal.
    fn nested_guard(
        &mut self,
        o: &ObjectPattern<'_>,
        nest: Nest<'_>,
        slot: &str,
        key: Option<&str>,
        indent: usize,
        out: &mut Vec<String>,
    ) {
        if o.properties.first().is_some_and(|p| !p.computed) {
            return;
        }
        // V8 leaves out a computed key (J105-SCX) and an index (`Cannot destructure 'src' as ...`).
        let key = key
            .filter(|k| !super::patterns::is_index(k))
            .map_or_else(|| "None".to_string(), py_str);
        let line = match nest {
            _ if o.properties.is_empty() && o.rest.is_some() => {
                format!("_js_destructure_empty({slot})")
            }
            Nest::Src(text) => format!("_js_destructure_guard({slot}, {}, {key})", py_str(text)),
            Nest::Param => format!("_js_destructure_param_guard({slot}, {key})"),
            Nest::Deep => format!("_js_destructure_empty({slot})"),
            Nest::Kind | Nest::Unknown | Nest::ForOf => {
                format!("_js_destructure_guard({slot}, None, {key})")
            }
        };
        out.push(format!("{}{line}", pad(indent)));
    }

    /// J87: `<names> = <value>` through the iterator, binding each name to what the value proves of
    /// its position; a fresh array of exactly that many items unpacks directly.
    fn destructured(
        &mut self,
        names: &[String],
        sources: &[Option<&str>],
        value: Py,
        text: Option<(String, bool)>,
    ) -> String {
        self.destructured_rest(names, sources, value, text, false)
    }

    /// J105-SC1: `destructured`, the last of `names` a `...rest` when `rest`.
    fn destructured_rest(
        &mut self,
        names: &[String],
        sources: &[Option<&str>],
        value: Py,
        text: Option<(String, bool)>,
        rest: bool,
    ) -> String {
        let count = names.len() - usize::from(rest);
        let helper = if rest {
            "_js_destructure_rest"
        } else {
            "_js_destructure"
        };
        let tuple = value.tuple.clone();
        for (i, source) in sources.iter().enumerate() {
            if let Some(source) = source {
                let fact = if value.top {
                    Fact::top()
                } else {
                    tuple
                        .as_ref()
                        .and_then(|t| t.get(i).cloned())
                        .unwrap_or_default()
                };
                self.bind(source, fact);
            }
        }
        match tuple {
            Some(t) if !rest && t.len() == names.len() && names.len() > 1 => {
                format!("{} = {}", names.join(", "), value.code)
            }
            // J105-SCX (SCR m5): a rest through its own helper, so `_js_destructure` is as before.
            _ => match text {
                None => format!(
                    "{} = {helper}({}, {count})",
                    unpack_target(names),
                    value.code,
                ),
                Some((text, call)) => format!(
                    "{} = {helper}({}, {count}, {}{})",
                    unpack_target(names),
                    value.code,
                    py_str(&text),
                    if call { ", True" } else { "" }
                ),
            },
        }
    }

    /// `const { a, b: c } = e`: one `_js_get` per property (a TypeError on `null`/`undefined`).
    pub(super) fn object_pattern_decl(
        &mut self,
        o: &ObjectPattern<'_>,
        source: PatternSource<'_, '_>,
        span: Span,
        indent: usize,
        out: &mut Vec<String>,
    ) {
        let init = match source {
            PatternSource::Init(Some(init)) => Some(init),
            PatternSource::Init(None) => {
                self.refuse(span, "destructuring declaration without initializer");
                return;
            }
            PatternSource::Param(..) | PatternSource::ForOf(..) | PatternSource::Nested(..) => None,
        };
        // J105-SC1: a nested object pattern reads its first property first, and that read raises
        // V8's TypeError on `undefined` / `null` (`Cannot read properties of undefined (reading
        // 'k')`); with no property to read, the enclosing pattern guards it (`nested_guard`,
        // `nested_default_guard`).
        if let PatternSource::Nested(..) = source
            && o.properties.is_empty()
            && o.rest.is_none()
        {
            return;
        }
        // J105-SCX: how V8 words what a nested pattern of this one reads (`Nest`).
        let render = match source {
            PatternSource::Init(Some(init)) => v8_render(init),
            _ => None,
        };
        let child = match (source, &render) {
            (PatternSource::Init(_), Some(text)) => Nest::Src(text),
            (PatternSource::Init(_), None) => Nest::Unknown,
            (PatternSource::Param(_, true, _), _) => Nest::Src(PARAM_WITH_DEFAULT),
            (PatternSource::Param(..), _) => Nest::Param,
            (PatternSource::ForOf(_, text), _) => Nest::Src(text),
            (PatternSource::Nested(..), _) => Nest::Deep,
        };
        // ADLC B3 (#27), R2.12: `...rest` binds a plain identifier; `{ ...rest }` alone is fine.
        let rest = match &o.rest {
            None => None,
            Some(r) => match &r.argument {
                BindingPattern::BindingIdentifier(id) => Some(id),
                other => {
                    self.refuse(other.span(), "object destructuring rest that is not a name");
                    return;
                }
            },
        };
        if let Some(init) = init
            && rest.is_none()
            && self.math_pattern(o, init, indent, out)
        {
            return;
        }
        let mut guard = None;
        let source = match (init, source) {
            (Some(init), _) => {
                let value = self.pattern_expr(init);
                if value.pure {
                    value.code
                } else {
                    let tmp = format!("_js_obj{}", self.tmp);
                    self.tmp += 1;
                    out.push(format!("{}{tmp} = {}", pad(indent), value.code));
                    tmp
                }
            }
            (None, PatternSource::Param(temp, has_default, _)) => {
                // ADLC B3 (#27), R2.13: `undefined` / `null` is V8's TypeError worded with the
                // value (not the source) and the first property; with a default on that property
                // V8 words it as a property read, which `_js_get` raises. J105-GF2: a parameter with a
                // default is worded by the default V8 wrote for it, whatever the value is.
                match first_key(o) {
                    FirstKey::Key(key) if has_default => {
                        let text = py_str(PARAM_WITH_DEFAULT);
                        guard = Some(format!("_js_destructure_guard({temp}, {text}, {key})"));
                    }
                    FirstKey::Key(key) => {
                        guard = Some(format!("_js_destructure_param_guard({temp}, {key})"));
                    }
                    FirstKey::Read => {}
                }
                temp.to_string()
            }
            (None, PatternSource::ForOf(temp, text)) => {
                // V8 words a for-of item that is `undefined` / `null` with `.for` as its source
                // text; with a default on the first property, as a property read (`_js_get`).
                if let FirstKey::Key(key) = first_key(o) {
                    guard = Some(format!("_js_destructure_guard({temp}, \"{text}\", {key})"));
                }
                temp.to_string()
            }
            (None, PatternSource::Nested(temp, _)) => temp.to_string(),
            (None, PatternSource::Init(_)) => unreachable!("an initializer is the Some arm"),
        };
        // J105-SCX (SCR m1, n32 / n34; driver ruling 2026-12-22, G6 class `destructure-guard`):
        // with or without a rest, V8's text for `null` / `undefined`. An object or array literal
        // initializer is neither, so it needs no guard.
        let literal = init.is_some_and(|init| {
            matches!(
                strip(init),
                Expression::ObjectExpression(_) | Expression::ArrayExpression(_)
            )
        });
        if let (Some(init), false) = (init, literal) {
            // `null` / `undefined` is a TypeError worded with the source text and the first
            // property, which V8 words differently when that property has a default (the read
            // `_js_get` raises as JS does).
            if let FirstKey::Key(key) = first_key(o) {
                let text = printable_source(init)
                    .or_else(|| v8_render(init))
                    .map_or_else(|| "None".to_string(), |t| py_str(&t));
                guard = Some(format!("_js_destructure_guard({source}, {text}, {key})"));
            }
        }
        // J105-GY2: a first property that is an object pattern with a default: V8 words its TypeError with that
        // default's text, wherever the pattern stands (`Cannot destructure property 'a' of '{}' as it is null.`).
        if !literal
            && let Some(p) = o.properties.first().filter(|p| !p.computed)
            && let BindingPattern::AssignmentPattern(d) = &p.value
            && let (BindingPattern::ObjectPattern(_), Some(key)) = (&d.left, pattern_key(&p.key))
        {
            let text = v8_render(&d.right).map_or_else(|| "None".to_string(), |t| py_str(&t));
            guard = Some(format!(
                "_js_destructure_guard({source}, {text}, {})",
                py_str(&key)
            ));
        }
        out.extend(guard.map(|guard| format!("{}{guard}", pad(indent))));
        let mut computed_keys: Vec<String> = Vec::new();
        for property in &o.properties {
            // ADLC B3 (#27): `{ k = d }` / `{ k: x = d }`, a default: `d` evaluated, in order, only
            // when the property reads `undefined` (not `null`), as JS's destructuring does.
            let (target, default) = match &property.value {
                BindingPattern::AssignmentPattern(a) => (&a.left, Some(&a.right)),
                other => (other, None),
            };
            // J105-SCX (SCR m1): a computed key is evaluated once, in order, to its property key
            // (`_js_property_key`), and read with it; the rest leaves it out at run time.
            let (key, key_code) = if property.computed {
                let Some(expr) = property.key.as_expression() else {
                    self.refuse(property.span, "nested, computed or defaulted destructuring");
                    continue;
                };
                if !self.ctx.async_members.is_empty() {
                    self.refuse(property.span, ASYNC_MEMBER_REFUSAL);
                    continue;
                }
                let value = self.pattern_expr(expr);
                let tmp = format!("_js_key{}", self.tmp);
                self.tmp += 1;
                out.push(format!(
                    "{}{tmp} = _js_property_key({})",
                    pad(indent),
                    value.code
                ));
                computed_keys.push(tmp.clone());
                (None, tmp)
            } else {
                let Some(key) = pattern_key(&property.key) else {
                    self.refuse(property.span, "nested, computed or defaulted destructuring");
                    continue;
                };
                let code = py_str(&key);
                (Some(key), code)
            };
            // J105-SC1: a nested pattern destructures what the property reads (after its
            // default), before the next property is read, as V8 does.
            let id = match target {
                BindingPattern::BindingIdentifier(id) => id,
                BindingPattern::ObjectPattern(_) | BindingPattern::ArrayPattern(_) => {
                    let tmp = format!("_js_obj{}", self.tmp);
                    self.tmp += 1;
                    out.push(format!(
                        "{}{tmp} = _js_get({source}, {key_code})",
                        pad(indent)
                    ));
                    let nest = if let Some(default) = default {
                        if !self.pattern_default(property.span, target, default, &tmp, indent, out)
                        {
                            continue;
                        }
                        self.nested_default_guard(target, default, &tmp, indent, out);
                        Nest::Kind
                    } else {
                        if let BindingPattern::ObjectPattern(n) = target {
                            self.nested_guard(n, child, &tmp, key.as_deref(), indent, out);
                        }
                        child
                    };
                    match target {
                        BindingPattern::ObjectPattern(n) => self.object_pattern_decl(
                            n,
                            PatternSource::Nested(&tmp, nest),
                            n.span,
                            indent,
                            out,
                        ),
                        BindingPattern::ArrayPattern(n) => self.array_pattern_decl(
                            n,
                            PatternSource::Nested(&tmp, nest),
                            n.span,
                            indent,
                            out,
                        ),
                        _ => {}
                    }
                    continue;
                }
                BindingPattern::AssignmentPattern(_) => {
                    self.refuse(property.span, "nested, computed or defaulted destructuring");
                    continue;
                }
            };
            // J103-C1: an async member taken out of its object would be called unseen.
            // J105-AS2: in package mode it is an ordinary function value.
            if !self.ctx.promise_model
                && key
                    .as_ref()
                    .is_some_and(|k| self.ctx.async_members.contains(k))
            {
                self.refuse(property.span, ASYNC_MEMBER_REFUSAL);
                continue;
            }
            let name = self.pattern_py(id.name.as_str());
            let target = if default.is_some() && self.pattern_hold != Hold::No {
                self.pattern_slot()
            } else {
                name.clone()
            };
            out.push(format!(
                "{}{target} = _js_get({source}, {key_code})",
                pad(indent)
            ));
            if let Some(default) = default {
                let names_rest =
                    rest.is_some_and(|r| reads_ident(self.text(default.span()), r.name.as_str()));
                // J105-SC1: or any binding of the declaration bound after this property.
                let names_later = self.pattern_ids.iter().any(|(pos, name)| {
                    *pos >= property.span.start && reads_ident(self.text(default.span()), name)
                });
                if self.pattern_hold != Hold::Var
                    && (names_rest
                        || names_later
                        || reads_ident(self.text(default.span()), id.name.as_str()))
                {
                    // `{ a = a }` reads `a` before it is initialized: a ReferenceError in JS.
                    self.refuse(
                        property.span,
                        "destructuring default that names its own binding",
                    );
                    continue;
                }
                let value = self.pattern_expr(default);
                out.push(format!("{}if {target} is _JS_UNDEFINED:", pad(indent)));
                out.push(format!("{}{target} = {}", pad(indent + 1), value.code));
                if name != target {
                    out.push(format!("{}{name} = {target}", pad(indent)));
                }
            }
            self.bind(id.name.as_str(), Fact::default());
        }
        if let Some(id) = rest {
            let mut taken = Vec::new();
            let mut computed = computed_keys.iter();
            for property in &o.properties {
                match pattern_key(&property.key) {
                    _ if property.computed => match computed.next() {
                        Some(tmp) => taken.push(tmp.clone()),
                        None => return,
                    },
                    Some(key) => taken.push(py_str(&key)),
                    None => return,
                }
            }
            let tuple = match taken.as_slice() {
                [] => "()".to_string(),
                [one] => format!("({one},)"),
                many => format!("({})", many.join(", ")),
            };
            let target = self.pattern_py(id.name.as_str());
            out.push(format!(
                "{}{target} = _js_object_rest({source}, {tuple})",
                pad(indent)
            ));
            self.bind(id.name.as_str(), Fact::default());
        }
    }

    /// J105-GY5: the Python name a pattern binds `name` as: a `catch` pattern's own, a module-level one's, a local's.
    fn pattern_py(&self, name: &str) -> String {
        if let Some(index) = self.catch_param(name) {
            return self.catch_params[index].1.clone();
        }
        match self.globals.get(name) {
            Some(py) if !self.is_scoped(name) => py.clone(),
            _ => self.local_py(name),
        }
    }

    fn pattern_slot(&mut self) -> String {
        let slot = format!("_js_obj{}", self.tmp);
        self.tmp += 1;
        slot
    }

    /// An expression inside a pattern (an initializer, a default, a computed key): the patterns of a function in it
    /// are their own.
    fn pattern_expr(&mut self, e: &Expression<'_>) -> Py {
        let hold = std::mem::replace(&mut self.pattern_hold, Hold::No);
        let ids = self.pattern_ids.clone();
        let value = self.expr(e);
        self.pattern_ids = ids;
        self.pattern_hold = hold;
        value
    }

    /// J105-GY5: `pattern` taken apart from `source`, its bindings written as `hold` says.
    pub(super) fn held_pattern(
        &mut self,
        pattern: &BindingPattern<'_>,
        source: PatternSource<'_, '_>,
        hold: Hold,
        indent: usize,
        out: &mut Vec<String>,
    ) {
        let hold = std::mem::replace(&mut self.pattern_hold, hold);
        self.param_pattern(pattern, source, indent, out);
        self.pattern_hold = hold;
    }

    /// J105-OC4: `const { sqrt, PI: pi } = Math`: `Math` is no value of the subset, but each member the pattern
    /// names has a value row; `false` (nothing written) when one has none or the pattern is any other.
    fn math_pattern(
        &mut self,
        o: &ObjectPattern<'_>,
        init: &Expression<'_>,
        indent: usize,
        out: &mut Vec<String>,
    ) -> bool {
        if !matches!(strip(init), Expression::Identifier(id) if id.name == "Math")
            || !self.names_global("Math")
        {
            return false;
        }
        let mut reads = Vec::new();
        for property in &o.properties {
            let (BindingPattern::BindingIdentifier(id), Some(key), false) = (
                &property.value,
                pattern_key(&property.key),
                property.computed,
            ) else {
                return false;
            };
            let Some(py) = self.member_row("Math", &key, property.span) else {
                return false;
            };
            reads.push((id.name.as_str(), py.code));
        }
        for (name, code) in reads {
            let target = self.pattern_py(name);
            out.push(format!("{}{target} = {code}", pad(indent)));
            self.bind(name, Fact::default());
        }
        true
    }

    /// `[a, b] = e` (an expression statement): as the declaration, into existing locals.
    pub(super) fn array_assignment(
        &mut self,
        t: &ArrayAssignmentTarget<'_>,
        right: &Expression<'_>,
        indent: usize,
        out: &mut Vec<String>,
    ) {
        if t.rest.is_some() {
            self.refuse(t.span, "destructuring rest element");
            return;
        }
        let mut names = Vec::new();
        let mut sources: Vec<Option<&str>> = Vec::new();
        // J105-SYX (m3): `this.#a` (a private field of the class) as a target: every element is
        // taken into a temporary, then written in order (a write that throws, the field's
        // initializer not run yet, leaves the later targets as JS does).
        let has_private = t.elements.iter().any(|e| {
            matches!(
                e,
                Some(AssignmentTargetMaybeDefault::PrivateFieldExpression(_))
            )
        });
        let mut private_writes = Vec::new();
        for element in &t.elements {
            match element {
                Some(AssignmentTargetMaybeDefault::AssignmentTargetIdentifier(id))
                    if has_private =>
                {
                    let target = self.local_target(id.name.as_str(), id.span);
                    self.tmp += 1;
                    let temp = format!("_js_t{}", self.tmp);
                    private_writes.push(format!("{} = {temp}", target.code));
                    names.push(temp);
                    sources.push(Some(id.name.as_str()));
                }
                Some(AssignmentTargetMaybeDefault::AssignmentTargetIdentifier(id)) => {
                    let target = self.local_target(id.name.as_str(), id.span);
                    if let Some(check) = self.early_check(id.name.as_str(), id.span.start) {
                        out.push(format!("{}{check}", pad(indent)));
                    }
                    names.push(target.code);
                    sources.push(Some(id.name.as_str()));
                }
                Some(AssignmentTargetMaybeDefault::PrivateFieldExpression(p))
                    if !p.optional && self.instance_this(&p.object) =>
                {
                    let Some(private) = self
                        .private(p.field.name.as_str())
                        .filter(|private| private.kind == PrivateKind::Field)
                    else {
                        self.refuse(p.span, "destructuring assignment target");
                        return;
                    };
                    self.tmp += 1;
                    let temp = format!("_js_t{}", self.tmp);
                    private_writes.push(self.private_write(&private, None, &temp, true));
                    names.push(temp);
                    sources.push(None);
                }
                // J105-EXX (EXR B2): a hole is the reserved `_js_hole`, never Python's `_`, which
                // is a name a source may bind (`let _ = ...`); SC's declaration and for-of
                // paths take the same name.
                None => {
                    names.push("_js_hole".to_string());
                    sources.push(None);
                }
                Some(other) => {
                    self.refuse(other.span(), "destructuring assignment target");
                    return;
                }
            }
        }
        // J105-EXX (EXR m3, driver ruling 2026-12-22 "swap tuple"): names only, no hole, from an
        // array literal of as many elements, none a spread or a hole: Python's tuple assignment
        // (`a, b = b, a`). JS evaluates the literal in full, then assigns left to right; so does
        // Python, and iterating a fresh array literal has no effect to observe.
        let swap = names.len() > 1
            && sources.iter().all(Option::is_some)
            && matches!(strip(right), Expression::ArrayExpression(arr)
            if arr.elements.len() == names.len()
                && arr.elements.iter().all(|e| {
                    !matches!(e, ArrayExpressionElement::SpreadElement(_) | ArrayExpressionElement::Elision(_))
                }));
        self.iterates(right);
        let value = self.expr(right);
        let code = value.code.clone();
        let mut line = self.destructured(&names, &sources, value, None);
        let list = format!("{} = {code}", names.join(", "));
        if swap
            && line == list
            && let Some(inner) = code.strip_prefix('[').and_then(|c| c.strip_suffix(']'))
            && bracket_closes_at_end(&code)
        {
            line = format!("{} = {inner}", names.join(", "));
        }
        out.push(format!("{}{line}", pad(indent)));
        for write in private_writes {
            out.push(format!("{}{write}", pad(indent)));
        }
    }
}

/// `a, b` / `[a]` as a Python unpacking target.
fn unpack_target(names: &[String]) -> String {
    if names.len() == 1 {
        format!("[{}]", names[0])
    } else {
        names.join(", ")
    }
}

/// How V8 words an object pattern's `null` / `undefined` by the pattern's first property.
enum FirstKey {
    /// As the read of a name with a default, which `_js_get` raises.
    Read,
    /// With the source's text and this key (Python's text of it): `None` for a computed one, or none.
    Key(String),
}

fn first_key(o: &ObjectPattern<'_>) -> FirstKey {
    let first = o.properties.first().filter(|p| !p.computed);
    if first.is_some_and(|p| matches!(p.value, BindingPattern::AssignmentPattern(_))) {
        return FirstKey::Read;
    }
    let key = first.and_then(|p| pattern_key(&p.key));
    FirstKey::Key(key.map_or_else(|| "None".to_string(), |k| py_str(&k)))
}

/// J105-SC1: the key a destructuring property reads: `property_key_name`'s, or a string literal
/// key no identifier spells (`"~standard"`, `"a-b"`). Such a key can only be an own property
/// a plain object or `_js_set` stored under its JS spelling, so `_js_get` reads it as JS does;
/// an identifier-like key with a `$` stays refused (a class field's Python spelling differs).
fn pattern_key(key: &PropertyKey<'_>) -> Option<String> {
    property_key_name(key).or_else(|| match key {
        // J105-SCX (SCR m1): one that starts with a digit (`'10'`) is no identifier either.
        PropertyKey::StringLiteral(s) => s.value.as_str().map(str::to_string).filter(|k| {
            k.is_empty()
                || k.starts_with(|c: char| c.is_ascii_digit())
                || !k
                    .chars()
                    .all(|c| c.is_ascii_alphanumeric() || c == '_' || c == '$')
        }),
        // J105-GY2: a number JS prints as it is written (`{ 0: a }`).
        PropertyKey::NumericLiteral(n) => (n.raw.as_ref())
            .map(|raw| raw.to_string())
            .filter(|raw| super::patterns::canonical_number(raw)),
        _ => None,
    })
}

/// J105-PT105: the argument that names `said`, if any.
fn said_arg(said: Option<&str>) -> String {
    said.map_or(String::new(), |said| format!(", text={}", py_str(said)))
}

/// J105-PT105: whom V8 names when the last of `params`, an array pattern, gets a value that does not iterate: its
/// message is made from the last place the code before it recorded, the callee of a call or a `new` a default makes,
/// whether that default ran or not. None where that is no such place: then it says the value's kind.
pub(super) fn param_said(params: &[FormalParameter<'_>]) -> Option<String> {
    for (back, p) in params.iter().rev().enumerate() {
        if back > 0 && !matches!(p.pattern, BindingPattern::BindingIdentifier(_)) {
            return pattern_place(&p.pattern);
        }
        if let Some(Some(place)) = p.initializer.as_ref().map(|e| last_place(e)) {
            return place;
        }
    }
    None
}

/// The callee in the default of the last name `pattern` binds, the last place binding it records, if it is one.
fn pattern_place(pattern: &BindingPattern<'_>) -> Option<String> {
    match pattern {
        BindingPattern::BindingIdentifier(_) => None,
        BindingPattern::ObjectPattern(o) if o.rest.is_some() => None,
        BindingPattern::ObjectPattern(o) => pattern_place(&o.properties.last()?.value),
        BindingPattern::ArrayPattern(a) if a.rest.is_some() => None,
        BindingPattern::ArrayPattern(a) => pattern_place(a.elements.last()?.as_ref()?),
        BindingPattern::AssignmentPattern(a) => match &a.left {
            BindingPattern::BindingIdentifier(_) => last_place(&a.right).flatten(),
            nested => pattern_place(nested),
        },
    }
}

/// The last place evaluating `e` records: None when it records none, `Some(None)` when it is no callee.
fn last_place(e: &Expression<'_>) -> Option<Option<String>> {
    match strip(e) {
        Expression::ArrowFunctionExpression(_) | Expression::FunctionExpression(_) => None,
        e if e.is_literal() => None,
        Expression::ArrayExpression(a) => a.elements.iter().rev().find_map(|item| match item {
            ArrayExpressionElement::Elision(_) => None,
            item => item.as_expression().map_or(Some(None), last_place),
        }),
        Expression::ObjectExpression(o) => o.properties.iter().rev().find_map(|p| match p {
            ObjectPropertyKind::ObjectProperty(p) if !p.computed => last_place(&p.value),
            _ => Some(None),
        }),
        Expression::TemplateLiteral(t) => t.expressions.iter().rev().find_map(last_place),
        Expression::CallExpression(c) if !c.optional => Some(callee_text(&c.callee)),
        Expression::NewExpression(n) => Some(callee_text(&n.callee)),
        _ => Some(None),
    }
}
