# crabpot runtime submodule `_date` (J105-DT1, C12c `Date`): the Date value as Node 26.13 answers it. A Date is one

# time value (`_JsDate._t`: whole milliseconds since the epoch within TimeClip's range, or the float NaN); every
# field is computed when it is read. Local time follows ECMA-262 21.4.1.25-26 as V8 does (a gap moves forward, an
# overlap takes the earlier instant) through `zoneinfo`'s `fold=0`, in the zone `TZ` names: `UTC` (no `zoneinfo`) or
# `America/New_York` (proven for 1970..2037); any other zone, or a time outside that range there, is refused. The core
# reaches a Date only through `_JsTimeBase`'s methods (docs/compiler/architecture.md, "`_date`"), and a program
# loads this file only when a row's helper here runs. Every name here is also a name of the core (`__all__`).
from .runtime import (  # noqa: F401
    _Final,
    _JS_OBJECT_PROTO_NAMES,
    _JS_UNDEFINED,
    _JsNullProto,
    _JsObj,
    _JsTimeBase,
    _js_call_member,
    _js_civil,
    _js_date_parse,
    _js_date_to_iso,
    _js_date_utc,
    _js_importlib,
    _js_is_number,
    _js_math,
    _js_now,
    _js_re,
    _js_sub,
    _js_to_number,
    _js_to_primitive,
    _js_typeof,
    _mypyc_attr,
)

__all__ = [
    "_JS_DT_DAY",
    "_JS_DT_EXACT",
    "_JS_DT_ENV",
    "_JS_DT_FIRST",
    "_JS_DT_LAST",
    "_JS_DT_NAMES",
    "_JS_DT_ZONES",
    "_JS_DT_WEEKDAYS",
    "_JS_DT_MONTHS",
    "_JS_DT_SETTERS",
    "_js_dt_en_us",
    "_js_dt_clip",
    "_js_dt_day",
    "_js_dt_fma",
    "_js_dt_make",
    "_js_dt_fields",
    "_js_dt_outside",
    "_js_dt_zone",
    "_js_dt_local",
    "_js_dt_local_utc",
    "_js_dt_set",
    "_js_dt_set_time",
    "_JsDate",
    "_js_dt_other",
    "_js_dt_read",
    "_js_m_getFullYear",
    "_js_m_getMonth",
    "_js_m_getDate",
    "_js_m_getDay",
    "_js_m_getHours",
    "_js_m_getMinutes",
    "_js_m_getSeconds",
    "_js_m_getMilliseconds",
    "_js_m_getUTCFullYear",
    "_js_m_getUTCMonth",
    "_js_m_getUTCDate",
    "_js_m_getUTCDay",
    "_js_m_getUTCHours",
    "_js_m_getUTCMinutes",
    "_js_m_getUTCSeconds",
    "_js_m_getUTCMilliseconds",
    "_js_m_getTimezoneOffset",
    "_js_m_setMilliseconds",
    "_js_m_setSeconds",
    "_js_m_setMinutes",
    "_js_m_setHours",
    "_js_m_setDate",
    "_js_m_setMonth",
    "_js_m_setFullYear",
    "_js_m_setUTCMilliseconds",
    "_js_m_setUTCSeconds",
    "_js_m_setUTCMinutes",
    "_js_m_setUTCHours",
    "_js_m_setUTCDate",
    "_js_m_setUTCMonth",
    "_js_m_setUTCFullYear",
    "_js_m_setTime",
    "_js_m_toUTCString",
    "_js_m_toDateString",
    "_js_m_toTimeString",
    "_js_m_toLocaleDateString",
    "_js_m_toLocaleTimeString",
    "_js_m_toLocaleString",
    "_JS_DT_MONTH_NAMES",
    "_JS_DT_TIME",
    "_JS_DT_YEAR",
    "_JS_DT_MONTH_RE",
    "_JS_DT_WEEKDAY_RE",
    "_JS_DT_FORMS",
    "_js_dt_offset",
    "_js_dt_parse_legacy",
    "_js_dt_new",
    "_js_dt_call",
    "_js_dt_utc",
]

_JS_DT_DAY: _Final = 86_400_000
_JS_DT_EXACT: _Final = 2**53
_JS_DT_ENV: _Final = _js_importlib.import_module("os").environ
# The range of time values in which a local-time answer in a zone other than UTC is proven: a day either side of
# 1970-01-01T00:00Z .. 2038-01-01T00:00Z, so that every local time of the years 1970..2037 is in it in any zone.
_JS_DT_FIRST: _Final = -86_400_000
_JS_DT_LAST: _Final = 2_145_916_800_000 + 86_400_000
# The zones whose local time is proven, with ICU's long names (standard, daylight) as Node 26.13.0 prints them.
_JS_DT_NAMES: _Final = {
    "UTC": ("Coordinated Universal Time", "Coordinated Universal Time"),
    "America/New_York": ("Eastern Standard Time", "Eastern Daylight Time"),
}
_JS_DT_ZONES: dict = {}
_JS_DT_WEEKDAYS: _Final = ("Sun", "Mon", "Tue", "Wed", "Thu", "Fri", "Sat")
_JS_DT_MONTHS: _Final = ("Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug", "Sep", "Oct", "Nov", "Dec")

# Date.prototype setters by part: the index in (year, month, day, hours, minutes, seconds, ms) of the first argument,
# and how many arguments the method reads (the rest are evaluated and ignored).
_JS_DT_SETTERS: _Final = {
    "Milliseconds": (6, 1),
    "Seconds": (5, 2),
    "Minutes": (4, 3),
    "Hours": (3, 4),
    "Date": (2, 1),
    "Month": (1, 2),
    "FullYear": (0, 3),
}


def _js_dt_en_us():
    """Whether Node's default locale is en-US here: it follows the first of `LC_ALL`, `LC_MESSAGES` and `LANG` that is
    set (none set: en-US), and that is en-US for `C`, `POSIX` and `en_US` (any case), each alone or with a plain
    codeset (`C.UTF-8`, `en_US.UTF-8`). Anything else, `en_GB`, an empty value, `posix`, a `@modifier`, is not
    proven: a locale-dependent answer is refused."""
    for key in ("LC_ALL", "LC_MESSAGES", "LANG"):
        if key in _JS_DT_ENV:
            name, dot, codeset = _JS_DT_ENV[key].partition(".")
            if dot and not codeset.replace("-", "").replace("_", "").isalnum():
                return False
            return name in ("C", "POSIX") or name.lower() == "en_us"
    return True


def _js_dt_clip(t):
    """TimeClip: not finite or past 8.64e15 in magnitude is NaN; else truncated toward zero (so -0 is 0)."""
    if t != t or t in (_js_math.inf, -_js_math.inf) or abs(t) > 8.64e15:
        return _js_math.nan
    return int(t)


def _js_dt_day(year, month, day):
    """The day number (days since 1970-01-01) of a proleptic Gregorian `year-month-day`, `month` 1..12, any `day`."""
    y = year - (month <= 2)
    era = y // 400
    yoe = y - era * 400
    doy = (153 * (month + (-3 if month > 2 else 9)) + 2) // 5 + day - 1
    return era * 146097 + yoe * 365 + yoe // 4 - yoe // 100 + doy - 719468


def _js_dt_fma(a, b, c):
    """`a * b + c` rounded once, as a fused multiply-add, for integral doubles `a`, `b`, `c`: the exact integer, then
    the nearest double (an infinity past the double range). A NaN or an infinity takes Python's own arithmetic."""
    if a != a or b != b or c != c or _js_math.inf in (abs(a), abs(b), abs(c)):
        return a * b + c
    exact = int(a) * int(b) + int(c)
    try:
        return float(exact)
    except OverflowError:
        return _js_math.inf if exact > 0 else -_js_math.inf


def _js_dt_make(year, month, day, hours, minutes, seconds, ms):
    """MakeDate(MakeDay(year, month, day), MakeTime(hours, minutes, seconds, ms)) on numbers: NaN when any is not
    finite or (V8) the year is past 1e6 or the month past 1e7 in magnitude, else each truncated toward zero
    (ToIntegerOrInfinity) and a month outside 0..11 carried into the year.
    J105-DTX (DTR B2): V8 computes in doubles, not exact integers: MakeDay is `double(first day - 1) + date`, MakeTime
    `h * 3.6e6 + m * 6e4 + s * 1e3 + ms` and MakeDate `day * 8.64e7 + time`, and Node v26.13.0 here (arm64) fuses each
    multiply with the add after it (`fma(s, 1e3, fma(h, 3.6e6, m * 6e4)) + ms`, `fma(day, 8.64e7, time)`: measured on
    4,000 cancelling cases, J105-DTX-scripts/b2). When every step is an integer within 2**53 both are the exact sum;
    when the fused and the unfused rounding differ (fields that cancel past 2**53), the answer depends on how V8 was
    built, so it is refused, never guessed."""
    fields = (year, month, day, hours, minutes, seconds, ms)
    for f in fields:
        if f != f or f in (_js_math.inf, -_js_math.inf):
            return _js_math.nan
    if not (-1e6 <= year <= 1e6 and -1e7 <= month <= 1e7):
        # V8's MakeDay limits, on the numbers as given (probed: 1000000.9 is NaN)
        return _js_math.nan
    y, m, d, h, mi, s, milli = (int(f) for f in fields)
    first = _js_dt_day(y + m // 12, m % 12 + 1, 1) - 1
    hh, mm, ss = h * 3_600_000, mi * 60_000, s * 1000
    t1 = hh + mm
    t2 = t1 + ss
    time = t2 + milli
    days = first + d
    whole = days * _JS_DT_DAY
    made = whole + time
    if max(abs(v) for v in (d, hh, mm, ss, milli, t1, t2, time, days, whole, made)) <= _JS_DT_EXACT:
        return made
    fd, fh, fmi, fs, fms = (float(v) for v in (d, h, mi, s, milli))
    fday = float(first) + fd
    plain = fday * 86400000.0 + (((fh * 3600000.0 + fmi * 60000.0) + fs * 1000.0) + fms)
    fused = _js_dt_fma(fday, 86400000.0, _js_dt_fma(fs, 1000.0, _js_dt_fma(fh, 3600000.0, fmi * 60000.0)) + fms)
    limit = 8.64e15 + 2 * _JS_DT_DAY
    if not (fused == plain or (not abs(fused) <= limit and not abs(plain) <= limit)):
        raise _js_dt_outside(
            "a Date whose fields cancel past 2**53 (V8 rounds that time value differently when its build fuses"
            " multiply-adds)"
        )
    if fused != fused or fused in (_js_math.inf, -_js_math.inf):
        return _js_math.nan
    return int(fused)


def _js_dt_fields(args):
    """The time value (before UTC/local and TimeClip) of `(year, month[, day, hours, minutes, seconds, ms])`, as
    `new Date(...)` and `Date.UTC(...)` read them: every argument ToNumber in order, a missing month 0, a missing day
    1, the rest 0, and a whole year 0..99 meaning 1900..1999."""
    nums = [_js_to_number(_js_to_primitive(a)) for a in args]
    year = nums[0] if nums else _js_math.nan
    if year == year and year not in (_js_math.inf, -_js_math.inf) and 0 <= int(year) <= 99:
        year = 1900 + int(year)
    rest = nums[1:7] + [0, 1, 0, 0, 0, 0][len(nums[1:7]) :]
    return _js_dt_make(year, *rest)


def _js_dt_outside(what):
    return TypeError(f"crabpot: {what} is outside the subset")


def _js_dt_zone():
    """The zone of local time, from `TZ`: None for UTC, else the cached `zoneinfo.ZoneInfo` of a proven zone
    (imported here, the first time it is needed). Any other zone, `TZ` unset (Node takes the machine's) or empty is
    refused: a local-time answer there is not proven."""
    key = _JS_DT_ENV.get("TZ")
    if key == "UTC":
        return None
    if key not in _JS_DT_ZONES:
        if key not in _JS_DT_NAMES:
            raise _js_dt_outside(
                f"local time in TZ={key!r} (proven: {', '.join(sorted(_JS_DT_NAMES))})"
                if key
                else "local time with TZ unset or empty (Node takes the machine's zone)"
            )
        _JS_DT_ZONES[key] = _js_importlib.import_module("zoneinfo").ZoneInfo(key)
    return _JS_DT_ZONES[key]


def _js_dt_local(t):
    """(offset in ms, daylight?) of local time at the time value `t` (an int): LocalTime(t) is `t + offset`."""
    zone = _js_dt_zone()
    if zone is None:
        return 0, False
    if not _JS_DT_FIRST <= t < _JS_DT_LAST:
        raise _js_dt_outside(f"local time in {zone.key} before 1970 or after 2037 (not proven)")
    moment = _js_importlib.import_module("datetime").datetime.fromtimestamp(t // 1000, zone)
    return int(moment.utcoffset().total_seconds()) * 1000, bool(moment.dst())


def _js_dt_local_utc(local):
    """UTC(t) of a local time value (an int, or NaN): the offset of that wall-clock time with `fold=0`, which in a gap
    is the offset before the transition (02:30 becomes 03:30) and in an overlap the earlier instant's, as V8 answers."""
    if local != local:
        return local
    zone = _js_dt_zone()
    if zone is None:
        return local
    days, rest = divmod(local, _JS_DT_DAY)
    year, month, day = _js_civil(days)
    if not 1970 <= year <= 2037:
        raise _js_dt_outside(f"local time in {zone.key} before 1970 or after 2037 (not proven)")
    wall = _js_importlib.import_module("datetime").datetime(
        year, month, day, rest // 3_600_000, rest // 60_000 % 60, rest // 1000 % 60, tzinfo=zone, fold=0
    )
    t = local - int(wall.utcoffset().total_seconds()) * 1000
    if not _JS_DT_FIRST <= t < _JS_DT_LAST:
        raise _js_dt_outside(f"local time in {zone.key} before 1970 or after 2037 (not proven)")
    return t


def _js_dt_set(date, part, local, args):
    """`date.set<Part>(...args)` (or `setUTC<Part>`): every argument ToNumber in order, then the date's own fields from
    `part` on are replaced (a field not given keeps its value), the time is made from them in local time or UTC and
    TimeClip'd, stored and answered. An invalid date stays NaN, except for `setFullYear`, which starts from time 0."""
    first, most = _JS_DT_SETTERS[part]
    nums = [_js_to_number(_js_to_primitive(a)) for a in args[:most]] or [_js_math.nan]
    t = date._t
    if t != t:
        if part != "FullYear":
            return t
        t = 0
    elif local:
        t += _js_dt_local(t)[0]
    days, rest = divmod(t, _JS_DT_DAY)
    year, month, day = _js_civil(days)
    fields = [year, month - 1, day, rest // 3_600_000, rest // 60_000 % 60, rest // 1000 % 60, rest % 1000]
    fields[first : first + len(nums)] = nums
    made = _js_dt_make(*fields)
    if local and made == made:
        made = _js_math.nan if abs(made) > 8.64e15 + _JS_DT_DAY else _js_dt_local_utc(made)
    date._t = _js_dt_clip(made)
    return date._t


def _js_dt_set_time(date, args):
    """`date.setTime(v)`: the time value ToNumber and TimeClip'd (no argument is NaN), stored and answered."""
    date._t = _js_dt_clip(_js_to_number(_js_to_primitive(args[0] if args else _JS_UNDEFINED)))
    return date._t


@_mypyc_attr(native_class=False)
class _JsDate(_JsTimeBase):
    """A Date: its time value `_t` (an int in TimeClip's range, or NaN for an invalid Date)."""

    __slots__ = ("_t",)
    _js_kind = "Date"

    def __init__(self, t):
        self._t = t

    def _js_time(self):
        return self._t

    def __sub__(self, other):
        """`d - x` where the lowering wrote Python's `-` (an operand it cannot type): ToNumeric of both, as `_js_sub`."""
        return _js_sub(self, other)

    def __rsub__(self, other):
        return _js_sub(other, self)

    def _js_field(self, part, local):
        t = self._t
        if t != t:
            return _js_math.nan
        if local:
            t += _js_dt_local(t)[0]
        if part == "Day":
            return (t // _JS_DT_DAY + 4) % 7
        return _js_date_utc(t, part)

    def _js_method(self, key):
        """The method `key` of a Date, called where it is read (`_js_call_member`); its arguments are ignored."""
        if key in ("getTime", "valueOf"):
            return lambda *_args: self._t
        if key.startswith("get"):
            local = not key.startswith("getUTC")
            part = key[3:] if local else key[6:]
            if part in ("FullYear", "Month", "Date", "Day", "Hours", "Minutes", "Seconds", "Milliseconds"):
                return lambda *_args: self._js_field(part, local)
            if key == "getTimezoneOffset":
                return lambda *_args: self._js_offset_minutes()
        if key == "setTime":
            return lambda *args: _js_dt_set_time(self, args)
        if key.startswith("set"):
            local = not key.startswith("setUTC")
            part = key[3:] if local else key[6:]
            if part in _JS_DT_SETTERS:
                return lambda *args: _js_dt_set(self, part, local, args)
        if key == "toISOString":
            return lambda *_args: _js_date_to_iso(self._t)
        if key == "toJSON":
            return lambda *_args: None if self._t != self._t else _js_date_to_iso(self._t)
        if key == "toString":
            return lambda *_args: self._js_text()
        if key == "toDateString":
            return lambda *_args: self._js_text("D")
        if key == "toTimeString":
            return lambda *_args: self._js_text("T")
        if key == "toUTCString":
            return lambda *_args: self._js_utc_text()
        if key.startswith("toLocale") and key[8:] in ("DateString", "TimeString", "String"):
            return lambda *args: self._js_locale_text({"D": "D", "T": "T", "S": "DT"}[key[8]], args)
        raise _js_dt_outside(f"Date.prototype.{key}")

    def _js_offset_minutes(self):
        t = self._t
        if t != t:
            return _js_math.nan
        offset = -_js_dt_local(t)[0]
        return offset // 60_000 if offset % 60_000 == 0 else offset / 60_000

    def _js_read(self, key):
        # J105-G1CXc: a Date owns no property and its prototype's are methods (`get...`, `set...`, `to...`, `valueOf`)
        # and Object.prototype's names; any other name (`length`) is `undefined`.
        if type(key) is str and key not in _JS_OBJECT_PROTO_NAMES and not key.startswith(("get", "set", "to")):
            return _JS_UNDEFINED
        raise _js_dt_outside(f"reading {key!r} of a Date")

    def _js_write(self, key, value):
        raise _js_dt_outside(f"writing {key!r} of a Date")

    def _js_calendar(self, local):
        """(year, month 1..12, day, ms of the day, offset in ms, daylight?, weekday 0..6) of a valid Date, in local
        time (`local`) or UTC."""
        t = self._t
        offset, daylight = _js_dt_local(t) if local else (0, False)
        days, rest = divmod(t + offset, _JS_DT_DAY)
        year, month, day = _js_civil(days)
        return year, month, day, rest, offset, daylight, (days + 4) % 7

    def _js_text(self, parts="DT"):
        """`Date.prototype.toString` (`parts` `DT`: `Thu Jan 01 1970 00:00:00 GMT+0000 (Coordinated Universal Time)`),
        `toDateString` (`D`: `Thu Jan 01 1970`) or `toTimeString` (`T`: `00:00:00 GMT+0000 (...)`), local time; an
        invalid Date is `Invalid Date`."""
        if self._t != self._t:
            return "Invalid Date"
        year, month, day, rest, offset, daylight, weekday = self._js_calendar(True)
        minutes = abs(offset) // 60_000
        date = f"{_JS_DT_WEEKDAYS[weekday]} {_JS_DT_MONTHS[month - 1]} {day:02d} {'-' if year < 0 else ''}{abs(year):04d}"
        time = (
            f"{rest // 3_600_000:02d}:{rest // 60_000 % 60:02d}:{rest // 1000 % 60:02d} "
            f"GMT{'-' if offset < 0 else '+'}{minutes // 60:02d}{minutes % 60:02d} "
            f"({_JS_DT_NAMES[_JS_DT_ENV['TZ']][daylight]})"
        )
        return date if parts == "D" else time if parts == "T" else date + " " + time

    def _js_utc_text(self):
        """`Date.prototype.toUTCString`: `Thu, 01 Jan 1970 00:00:00 GMT` (a year below 0 as `-0001`, 10000 as is)."""
        if self._t != self._t:
            return "Invalid Date"
        year, month, day, rest, _offset, _daylight, weekday = self._js_calendar(False)
        return (
            f"{_JS_DT_WEEKDAYS[weekday]}, {day:02d} {_JS_DT_MONTHS[month - 1]} {'-' if year < 0 else ''}{abs(year):04d} "
            f"{rest // 3_600_000:02d}:{rest // 60_000 % 60:02d}:{rest // 1000 % 60:02d} GMT"
        )

    def _js_locale_text(self, parts, args):
        """`toLocaleDateString()` (`D`), `toLocaleTimeString()` (`T`) or `toLocaleString()` (`DT`) in en-US, local
        time: `1/2/2026`, `3:04:05 PM`, `1/2/2026, 3:04:05 PM` (the year as ICU's Gregorian era-less year, 1 - year at
        or below 0). With an argument, or in any locale the process does not name en-US, outside the subset."""
        if args or not _js_dt_en_us():
            raise _js_dt_outside("toLocale*String with arguments or outside the en-US locale")
        if self._t != self._t:
            return "Invalid Date"
        year, month, day, rest, _offset, _daylight, _weekday = self._js_calendar(True)
        date = f"{month}/{day}/{year if year > 0 else 1 - year}"
        hour = rest // 3_600_000
        time = f"{hour % 12 or 12}:{rest // 60_000 % 60:02d}:{rest // 1000 % 60:02d} {'AM' if hour < 12 else 'PM'}"
        return date if parts == "D" else time if parts == "T" else date + ", " + time

    def _js_keys(self):
        return []

    def _js_json_text(self):
        if self._t != self._t:
            return "null"
        return '"' + _js_date_to_iso(self._t) + '"'


def _js_dt_other(receiver, key, args):
    """`receiver.key(...args)` where `receiver` is not a Date: a nullish receiver is Node's TypeError, a function
    held under `key` is called and its answer passed through unchanged, as Node does (J105-DTX, DTR M1: the row's
    `returns` binds only for a Date, and the site claims no type), and anything else (JS: `... is not a function`,
    worded by the source text) is outside the subset."""
    fn = _js_call_member(receiver, key, key)
    if _js_typeof(fn) != "function" or getattr(fn, "__name__", "") == "not_callable":
        raise _js_dt_outside(f".{key}() of this receiver")
    return fn(*args)


def _js_dt_read(receiver, key, args):
    """The Date method `key` of `receiver`, called with `args`; the call's arguments were evaluated first."""
    if isinstance(receiver, _JsDate):
        return receiver._js_method(key)(*args)
    return _js_dt_other(receiver, key, args)


def _js_m_getFullYear(receiver, *args):
    """`receiver.getFullYear()`: local FullYear of a Date (NaN when invalid); `args` are evaluated, ignored."""
    return _js_dt_read(receiver, "getFullYear", args)

def _js_m_getMonth(receiver, *args):
    """`receiver.getMonth()`: local Month of a Date (NaN when invalid); `args` are evaluated, ignored."""
    return _js_dt_read(receiver, "getMonth", args)

def _js_m_getDate(receiver, *args):
    """`receiver.getDate()`: local Date of a Date (NaN when invalid); `args` are evaluated, ignored."""
    return _js_dt_read(receiver, "getDate", args)

def _js_m_getDay(receiver, *args):
    """`receiver.getDay()`: local Day of a Date (NaN when invalid); `args` are evaluated, ignored."""
    return _js_dt_read(receiver, "getDay", args)

def _js_m_getHours(receiver, *args):
    """`receiver.getHours()`: local Hours of a Date (NaN when invalid); `args` are evaluated, ignored."""
    return _js_dt_read(receiver, "getHours", args)

def _js_m_getMinutes(receiver, *args):
    """`receiver.getMinutes()`: local Minutes of a Date (NaN when invalid); `args` are evaluated, ignored."""
    return _js_dt_read(receiver, "getMinutes", args)

def _js_m_getSeconds(receiver, *args):
    """`receiver.getSeconds()`: local Seconds of a Date (NaN when invalid); `args` are evaluated, ignored."""
    return _js_dt_read(receiver, "getSeconds", args)

def _js_m_getMilliseconds(receiver, *args):
    """`receiver.getMilliseconds()`: local Milliseconds of a Date (NaN when invalid); `args` are evaluated, ignored."""
    return _js_dt_read(receiver, "getMilliseconds", args)

def _js_m_getUTCFullYear(receiver, *args):
    """`receiver.getUTCFullYear()`: UTC FullYear of a Date (NaN when invalid); `args` are evaluated, ignored."""
    return _js_dt_read(receiver, "getUTCFullYear", args)

def _js_m_getUTCMonth(receiver, *args):
    """`receiver.getUTCMonth()`: UTC Month of a Date (NaN when invalid); `args` are evaluated, ignored."""
    return _js_dt_read(receiver, "getUTCMonth", args)

def _js_m_getUTCDate(receiver, *args):
    """`receiver.getUTCDate()`: UTC Date of a Date (NaN when invalid); `args` are evaluated, ignored."""
    return _js_dt_read(receiver, "getUTCDate", args)

def _js_m_getUTCDay(receiver, *args):
    """`receiver.getUTCDay()`: UTC Day of a Date (NaN when invalid); `args` are evaluated, ignored."""
    return _js_dt_read(receiver, "getUTCDay", args)

def _js_m_getUTCHours(receiver, *args):
    """`receiver.getUTCHours()`: UTC Hours of a Date (NaN when invalid); `args` are evaluated, ignored."""
    return _js_dt_read(receiver, "getUTCHours", args)

def _js_m_getUTCMinutes(receiver, *args):
    """`receiver.getUTCMinutes()`: UTC Minutes of a Date (NaN when invalid); `args` are evaluated, ignored."""
    return _js_dt_read(receiver, "getUTCMinutes", args)

def _js_m_getUTCSeconds(receiver, *args):
    """`receiver.getUTCSeconds()`: UTC Seconds of a Date (NaN when invalid); `args` are evaluated, ignored."""
    return _js_dt_read(receiver, "getUTCSeconds", args)

def _js_m_getUTCMilliseconds(receiver, *args):
    """`receiver.getUTCMilliseconds()`: UTC Milliseconds of a Date (NaN when invalid); `args` are evaluated, ignored."""
    return _js_dt_read(receiver, "getUTCMilliseconds", args)

def _js_m_getTimezoneOffset(receiver, *args):
    """`receiver.getTimezoneOffset()`: minutes UTC is ahead of local time (NaN when invalid); local time is proven in two zones."""
    return _js_dt_read(receiver, "getTimezoneOffset", args)


def _js_m_setMilliseconds(receiver, *args):
    """`receiver.setMilliseconds(...)`: a Date's local Milliseconds (and what follows it) set; answers the new time value."""
    return _js_dt_read(receiver, "setMilliseconds", args)


def _js_m_setSeconds(receiver, *args):
    """`receiver.setSeconds(...)`: a Date's local Seconds (and what follows it) set; answers the new time value."""
    return _js_dt_read(receiver, "setSeconds", args)


def _js_m_setMinutes(receiver, *args):
    """`receiver.setMinutes(...)`: a Date's local Minutes (and what follows it) set; answers the new time value."""
    return _js_dt_read(receiver, "setMinutes", args)


def _js_m_setHours(receiver, *args):
    """`receiver.setHours(...)`: a Date's local Hours (and what follows it) set; answers the new time value."""
    return _js_dt_read(receiver, "setHours", args)


def _js_m_setDate(receiver, *args):
    """`receiver.setDate(...)`: a Date's local Date (and what follows it) set; answers the new time value."""
    return _js_dt_read(receiver, "setDate", args)


def _js_m_setMonth(receiver, *args):
    """`receiver.setMonth(...)`: a Date's local Month (and what follows it) set; answers the new time value."""
    return _js_dt_read(receiver, "setMonth", args)


def _js_m_setFullYear(receiver, *args):
    """`receiver.setFullYear(...)`: a Date's local FullYear (and what follows it) set; answers the new time value."""
    return _js_dt_read(receiver, "setFullYear", args)


def _js_m_setUTCMilliseconds(receiver, *args):
    """`receiver.setUTCMilliseconds(...)`: a Date's UTC Milliseconds (and what follows it) set; answers the new time value."""
    return _js_dt_read(receiver, "setUTCMilliseconds", args)


def _js_m_setUTCSeconds(receiver, *args):
    """`receiver.setUTCSeconds(...)`: a Date's UTC Seconds (and what follows it) set; answers the new time value."""
    return _js_dt_read(receiver, "setUTCSeconds", args)


def _js_m_setUTCMinutes(receiver, *args):
    """`receiver.setUTCMinutes(...)`: a Date's UTC Minutes (and what follows it) set; answers the new time value."""
    return _js_dt_read(receiver, "setUTCMinutes", args)


def _js_m_setUTCHours(receiver, *args):
    """`receiver.setUTCHours(...)`: a Date's UTC Hours (and what follows it) set; answers the new time value."""
    return _js_dt_read(receiver, "setUTCHours", args)


def _js_m_setUTCDate(receiver, *args):
    """`receiver.setUTCDate(...)`: a Date's UTC Date (and what follows it) set; answers the new time value."""
    return _js_dt_read(receiver, "setUTCDate", args)


def _js_m_setUTCMonth(receiver, *args):
    """`receiver.setUTCMonth(...)`: a Date's UTC Month (and what follows it) set; answers the new time value."""
    return _js_dt_read(receiver, "setUTCMonth", args)


def _js_m_setUTCFullYear(receiver, *args):
    """`receiver.setUTCFullYear(...)`: a Date's UTC FullYear (and what follows it) set; answers the new time value."""
    return _js_dt_read(receiver, "setUTCFullYear", args)


def _js_m_setTime(receiver, *args):
    """`receiver.setTime(v)`: a Date's time value set from `v` (TimeClip'd); answers it."""
    return _js_dt_read(receiver, "setTime", args)


def _js_m_toUTCString(receiver, *args):
    """`receiver.toUTCString(...)`: a Date as `Thu, 01 Jan 1970 00:00:00 GMT`; `Invalid Date` for an invalid Date."""
    return _js_dt_read(receiver, "toUTCString", args)


def _js_m_toDateString(receiver, *args):
    """`receiver.toDateString(...)`: a Date's local date as `Thu Jan 01 1970`; `Invalid Date` for an invalid Date."""
    return _js_dt_read(receiver, "toDateString", args)


def _js_m_toTimeString(receiver, *args):
    """`receiver.toTimeString(...)`: a Date's local time as `00:00:00 GMT+0000 (Coordinated Universal Time)`; `Invalid Date` for an invalid Date."""
    return _js_dt_read(receiver, "toTimeString", args)


def _js_m_toLocaleDateString(receiver, *args):
    """`receiver.toLocaleDateString(...)`: a Date's local date in en-US, `1/2/2026`, no arguments; `Invalid Date` for an invalid Date."""
    return _js_dt_read(receiver, "toLocaleDateString", args)


def _js_m_toLocaleTimeString(receiver, *args):
    """`receiver.toLocaleTimeString(...)`: a Date's local time in en-US, `3:04:05 PM`, no arguments; `Invalid Date` for an invalid Date."""
    return _js_dt_read(receiver, "toLocaleTimeString", args)


def _js_m_toLocaleString(receiver, *args, _js_text=None):
    """`receiver.toLocaleString(...)`: a Date's local date and time in en-US, `1/2/2026, 3:04:05 PM`, no arguments; `Invalid Date` for an invalid Date.
    J105-RFX (RFR B6): with `_js_text` (the callee's text), an object that is not a Date is its [[Get]]'s call."""
    if _js_text is not None and type(receiver) in (_JsObj, _JsNullProto):
        return _js_call_member(receiver, "toLocaleString", _js_text)(*args)
    return _js_dt_read(receiver, "toLocaleString", args)


# J105-DT3: `Date.parse` / `new Date(string)` beyond ISO. V8's legacy parser reads far more than is listed here (a
# weekday is ignored, any word of three letters or more is a month by its first three, `Feb 30` rolls over, `10:60`
# is read oddly); only the shapes below are answered, each proven against Node 26.13.0 in both zones, and every other
# string with a digit in it is refused. A string with no ASCII digit is NaN (probed on 337,000 such strings: none
# was accepted). A form with no zone is local time (`_js_dt_local_utc`); `Z`, `GMT`, `UTC` or an offset is that instant.
_JS_DT_MONTH_NAMES: _Final = {
    name.lower(): i
    for i, full in enumerate(
        ("January", "February", "March", "April", "May", "June", "July", "August", "September", "October",
         "November", "December")
    )
    for name in (full, full[:3])
}
_JS_DT_TIME: _Final = r"(\d{1,2}):(\d{2})(?::(\d{2})(?:\.(\d+))?)?"
_JS_DT_YEAR: _Final = r"([1-9]\d{3})"
_JS_DT_MONTH_RE: _Final = "(" + "|".join(sorted(_JS_DT_MONTH_NAMES, key=len, reverse=True)) + ")"
_JS_DT_WEEKDAY_RE: _Final = "(?:(?:Sun|Mon|Tue|Wed|Thu|Fri|Sat),? )?"
_JS_DT_FORMS: _Final = (
    # 2026/12/21, 2026/1/5, each with ` 10:00[:00[.5]]`, then optionally `Z` or ` GMT`
    ("slash", _js_re.compile(rf"{_JS_DT_YEAR}/(\d{{1,2}})/(\d{{1,2}})(?: {_JS_DT_TIME}(Z| GMT)?)?\Z", _js_re.ASCII)),
    # 12/21/2026 [10:00[:00[.5]]]
    ("us", _js_re.compile(rf"(\d{{1,2}})/(\d{{1,2}})/{_JS_DT_YEAR}(?: {_JS_DT_TIME})?\Z", _js_re.ASCII)),
    # 2026-12-21 10:00[:00[.5]] then optionally Z, +05:30 or +0530
    ("space", _js_re.compile(rf"{_JS_DT_YEAR}-(\d{{2}})-(\d{{2}}) {_JS_DT_TIME}(Z|[+-]\d{{2}}:?\d{{2}})?\Z", _js_re.ASCII)),
    # [Mon[,] ]Dec 21[,] 2026, [Mon[,] ]21 Dec 2026, then optionally ` 10:00[:00[.5]]`, a zone and a name in
    # parentheses: Date.prototype.toString, toDateString, toUTCString (RFC 2822), and the plain `Dec 21 2026`
    (
        "named",
        _js_re.compile(
            rf"{_JS_DT_WEEKDAY_RE}(?:{_JS_DT_MONTH_RE} (\d{{1,2}}),? {_JS_DT_YEAR}|(\d{{1,2}}) {_JS_DT_MONTH_RE} {_JS_DT_YEAR})"
            # J105-DTX (DTR B1): a bare `+0530` only after a time; with no time V8 reads it as NaN (`Dec 21 2026
            # +0530`), while `GMT+0530`, `GMT`, `UTC` and `Z` alone are an offset.
            rf"(?:(?: {_JS_DT_TIME})(?: (GMT|UTC|Z|(?:GMT)?[+-]\d{{4}}))?|(?: (GMT|UTC|Z|GMT[+-]\d{{4}})))?"
            rf"(?: \([A-Za-z ]+\))?\Z",
            _js_re.ASCII | _js_re.IGNORECASE,
        ),
    ),
)


def _js_dt_offset(zone):
    """Minutes east of UTC of `GMT`, `UTC`, `Z` or `[GMT]+HHMM`, `+HH:MM`; None past 23:59 (V8 reads those, not proven)."""
    z = zone.strip().upper()
    if z in ("GMT", "UTC", "Z"):
        return 0
    digits = (z[3:] if z.startswith("GMT") else z).replace(":", "")
    hh, mm = int(digits[1:3]), int(digits[3:5])
    if hh > 23 or mm > 59:
        return None
    return -(hh * 60 + mm) if digits[0] == "-" else hh * 60 + mm


def _js_dt_parse_legacy(text):
    """`Date.parse(text)` for a string that is not ISO 8601: the fixed list of forms in `_JS_DT_FORMS`. A field out of
    range that V8 answers NaN for (month 13, day 0 or 32, hour 25) is NaN; a minute or second past 59, an hour 24
    with a fraction, an offset past 23:59, a year not of four digits, or any other shape is refused, never guessed."""
    for kind, pattern in _JS_DT_FORMS:
        m = pattern.match(text)
        if m is None:
            continue
        g = m.groups()
        if kind == "slash":
            year, month, day, time, zone = g[0], g[1], g[2], g[3:7], g[7]
        elif kind == "us":
            month, day, year, time, zone = g[0], g[1], g[2], g[3:7], None
        elif kind == "space":
            year, month, day, time, zone = g[0], g[1], g[2], g[3:7], g[7]
        else:
            name, day1, year1, day2, name2, year2 = g[0], g[1], g[2], g[3], g[4], g[5]
            time, zone = g[6:10], g[10] if g[10] is not None else g[11]
            if name is not None:
                month, day, year = _JS_DT_MONTH_NAMES[name.lower()] + 1, day1, year1
            else:
                month, day, year = _JS_DT_MONTH_NAMES[name2.lower()] + 1, day2, year2
        hour, minute, second, frac = time
        month, day, year = int(month), int(day), int(year)
        hour, minute, second = int(hour or 0), int(minute or 0), int(second or 0)
        if minute > 59 or second > 59 or (hour == 24 and frac is not None):
            break
        if not 1 <= month <= 12 or not 1 <= day <= 31 or hour > 24 or (hour == 24 and (minute or second)):
            return _js_math.nan
        offset = None if zone is None else _js_dt_offset(zone)
        if zone is not None and offset is None:
            break
        ms = int((frac or "0")[:3].ljust(3, "0"))
        t = _js_dt_make(year, month - 1, day, hour, minute, second, ms)
        if zone is None:
            return _js_dt_local_utc(t)
        return t - offset * 60000
    raise _js_dt_outside(
        f"Date.parse of {text!r}, not an ISO date-time string nor one of the legacy shapes this subset lists,"
    )


def _js_dt_new(*args):
    """`new Date(...)`: no argument is the clock; one is a Date's time value, else ToPrimitive (a string is
    `Date.parse`'s, anything else ToNumber); two to seven are fields in local time. TimeClip last."""
    if not args:
        return _JsDate(_js_now())
    if len(args) == 1:
        value = args[0]
        if isinstance(value, _JsDate):
            return _JsDate(value._t)
        value = _js_to_primitive(value, "default")
        if isinstance(value, str):
            return _JsDate(_js_dt_clip(_js_date_parse(value)))
        return _JsDate(_js_dt_clip(_js_to_number(value)))
    return _JsDate(_js_dt_clip(_js_dt_local_utc(_js_dt_fields(args))))


def _js_dt_call(*_args):
    """`Date()` called as a function: the clock's `toString()`, whatever the arguments."""
    return _JsDate(_js_now())._js_text()


def _js_dt_utc(*args):
    """`Date.UTC(year[, month, day, hours, minutes, seconds, ms])`: the fields in UTC, TimeClip'd; no year is NaN."""
    return _js_dt_clip(_js_dt_fields(args))
