---
type: chapter
title: "Typen"
status: draft
date: 2026-12-10
needs:
  - "[[48-for-each]]"
  - "[[53-purity]]"
---
# Typen

Woher ein Ausdruck seinen Typ bekommt, wo ein Typ erwartet wird und was an der Stelle eines Typs stehen darf. Die Sätze stehen in [[ADR-0036]], [[ADR-0063]] und, was bei mehreren Fehlern gilt, [[ADR-0109]]; welchen Typ eine Zahl hat, sagt [[ADR-0017]] ([[NUM-05]] bis [[NUM-09]]).

## Wie das Modell Typen bestimmt

Der Prüfer bestimmt die Typen eines Programms, bevor es läuft, nach [[TYPE-01]] und [[TYPE-02]]: Innerhalb eines Ausdrucks werden sie gemeinsam bestimmt, und ein Name hat einen Typ für alle seine Gebräuche. Ein Typ, den noch nichts festlegt, ist eine Variable (`Var`); ein bekannter Typ hat einen Namen und Argumente (`Con`), etwa `(List Int)`. Zwei Typen werden eins (`unify`), oder sie passen nicht zueinander; dann gibt es einen Befund mit dem Code der Stelle, die den Typ erwartet ([[TYPE-24]]), in der Zeile des Ausdrucks, der nicht passt ([[TYPE-26]] bis [[TYPE-28]]). Je Code und Zeile meldet der Prüfer der Typen einen Befund, auch wo in einer Zeile zwei Fehler gleicher Art stehen ([[TYPE-21]]). So kommt, was aus einem Fehler folgt, etwa der Typ der Zweige nach einem falschen `not` in `(if true 1 (not 3))`, nicht dazu, denn es steht in derselben Zeile. Das gilt nur für die Befunde des Prüfers der Typen; was andere Regeln melden, fasst er nicht zusammen. Ein Loch hat eine Variable wie ein Parameter ([[TYPE-06]], [[TYPE-35]]). Was nur die Bibliothek kennt und was nach einem Befund keinen Typ hat ([[TYPE-36]]), hat den Typ `ANY`: Er passt zu jedem und legt keinen fest (Kasten `library` in [[20-expressions]]).

```python
from dataclasses import replace


@dataclass(eq=False)
class Var:
    """A type that is not known yet."""
    line: int
    number: bool              # only Int or Float may stand for it: a number literal without a point, an operand of + - * / <
    use: object = None        # for a use of a name before the name has its type, the Binding; its meaning comes when the uses meet (TYPE-02)
    to: object = None         # the type it stands for, once known
    of: object = None         # at a use of a name, the type in the type of the name that this one is a copy of (copied)
    by: object = None         # (the code, the expression, whether it is the type of the expression or the one expected there, whether it is the whole of that type, whether the place gave the type itself) of the place that fixed it, or fixed that it is a number (expect)
    left: str = None          # what leaves the type open where nothing fixes it: an empty value, a call or a parameter (LEFT_OPEN), or WAITS
    texel: object = None      # where a texel operator takes the value (texel_view): the type of its texels, for it may be a raster of them or one such value
    near: bool = False        # with texel: a value of the CPU or one on the GPU with no dimension, no texture and no volume (either)
    added: object = None      # True: only a type of ADDED may stand for it: an element of sum or mean (COLL-71)
    listed: object = None     # the type of its elements: only a list of them or events may stand for it (COLL-74)
    valued: object = None     # True: no function may stand for it: what a calculation gives (waiting_type in chapter 73)


@dataclass(frozen=True)
class Con:
    """A known type: its name and its arguments, such as (List Int) or (Fn [Int] Float)."""
    name: str
    args: tuple = ()


INT, FLOAT, BOOL, STRING, KEYWORD, UNIT_TYPE, ID = (Con(n) for n in ('Int', 'Float', 'Bool', 'String', 'Keyword', 'Unit', 'Id'))
ANY = Con('?')                # what only the library knows, or what a finding leaves behind: it fits every type and fixes none
NUMBER = Con('Number')        # in what an earlier round found of a start value: an Int or a Float, and beside a hole nothing says which (whole)
ADDED = [INT, FLOAT, ANY]     # what may stand for a type that is added; 73-library adds its own
WAITS = 'waits'               # what comes of a type that is not known yet, such as its element: where nothing fixes that one, it alone is E-TYP-01
LEFT_OPEN = ('empty', 'call', 'parameter')    # at which of them E-TYP-01 stands, the first kind first (TYPE-29)
RASTERS = ('GpuValue', 'Texture', 'Volume')   # the types of a raster by its dimensions, 0, 2 and 3, each with the type of its texels
LAYERS = 'Record aus Rastern'                 # the name of the type of a record of rasters that draw gives: the record itself has none (DRAW-48)


def fn_type(params, result):
    return Con('Fn', tuple(params) + (result,))


def list_type(element):
    return Con('List', (element,))


def resolved(t):
    while isinstance(t, Var) and t.to is not None:
        t = t.to
    return t


def fixed_by(t, says=lambda t: known_of(t)):
    """The place that fixed a type (Var.by), where one did: the one that gave the type itself, else the one where the first
    of what stands for it learned something. What it knew from the start (says), no place gave it."""
    by, known = None, False
    while isinstance(t, Var):
        if t.by and t.by[4]:
            return t.by
        by, known = by if known else t.by, bool(known or t.by or says(t))
        t = t.to or t.texel
    return by


def seen(typ, t):
    """A type as far as it is known now. A use of a name has from the start what is known of the type of the name (copied);
    what was open there the uses give it when they meet (TYPE-02)."""
    return resolved(typ)


def copied(typ, copies):
    """The type of a name for one of its uses: what is open in it is open here for itself until the uses meet (TYPE-02)."""
    typ = resolved(typ)
    if isinstance(typ, Var):
        if typ not in copies:
            copies[typ] = Var(typ.line, typ.number, of=typ, near=typ.near, added=typ.added, valued=typ.valued)
            copies[typ].texel, copies[typ].listed = [part and copied(part, copies) for part in (typ.texel, typ.listed)]
        return copies[typ]
    return Con(typ.name, tuple(copied(a, copies) for a in typ.args))


def occurs(v, t):
    t = resolved(t)
    return t is v or any(occurs(v, part) for part in (t.args if isinstance(t, Con) else (t.texel, t.listed)) if part)


class Trail(list):
    """The steps taken, each (what, slot, what it held)."""
    met = None                # where a (GpuValue T) last met a T: whether they are one type, the place says (chapter 66)


def unify(a, b, trail, holes=True):
    """Make the two types one; all or nothing. The trail remembers each step, so that it can be undone. Without holes,
    what meets a hole or the library stays open."""
    mark = len(trail)
    if joined(a, b, trail, holes):
        return True
    undo(trail, mark)
    return False


def joined(a, b, trail, holes, by=None):
    by = next(filter(None, (fixed_by(x) for x in (a, b) if known_of(resolved(x)))), by)
    a, b = resolved(a), resolved(b)
    if a is b or not holes and ANY in (a, b):
        return True
    for x, y in ((a, b), (b, a)):
        if shape(x) == 'GpuValue' and y != ANY and shape(y) not in ('GpuValue', None):
            bind(trail, 'met', (x, y), trail)
            return joined(x.args[0], y, trail, holes, by)
    if isinstance(b, Var) and (isinstance(a, Con) or b.texel and (one_alone(a) or resolved(b.texel) is a)):
        a, b = b, a                                       # the variable first; of two the one that a raster could be
    if isinstance(a, Var):
        if occurs(a, b) or isinstance(b, Var) and b.listed is not None and (a.number or a.added):
            return False                                  # no type contains itself, and a number is no list
        if isinstance(b, Var) and a.number:
            bind(b, 'number', True, trail)                # what a stands for may only be a number too (NUM-08)
        if a.texel and resolved(a.texel) is not b and not joined_texels(a, b, trail, holes, by):
            return False
        if isinstance(b, Var) and a.added:
            bind(b, 'added', True, trail)                 # or only one of ADDED
        if a.listed and not joined_elements(a, b, trail, holes, by):
            return False
        if isinstance(b, Con) and (a.number and b not in (INT, FLOAT, ANY) or a.added and b not in ADDED or a.valued and b.name == 'Fn'):
            return False
        bind(a, 'to', b, trail)
        bind(a, 'by', a.by or by, trail)                  # what stands for the type now knows the place that fixed it too
        return True
    if a == ANY or b == ANY:
        for v in open_vars(b if a == ANY else a):       # what meets a hole or the library is fixed by nothing else
            joined(v, ANY, trail, holes)
        return True
    return a.name == b.name and len(a.args) == len(b.args) and all(joined(x, y, trail, holes) for x, y in zip(a.args, b.args))


def known_of(typ):
    """Does this type say anything yet? Of one that does not, a place knows only which other type it is (TYPE-32)."""
    return isinstance(typ, Con) or one_alone(typ) or typ.texel is not None


def joined_texels(a, b, trail, holes, by):
    """a, the type of a value that may be a raster, becomes b: their texels have one type, and what may be no texture
    and no volume becomes none (near)."""
    if isinstance(b, Var) and not one_alone(b):
        if a.near:
            bind(b, 'near', True, trail)
        if b.texel is None:
            if occurs(b, a.texel):
                return False
            bind(b, 'texel', a.texel, trail)
        return joined(a.texel, b.texel, trail, holes, by)
    return not (a.near and shape(b) in ('Texture', 'Volume')) and joined(a.texel, b.args[0] if shape(b) else b, trail, holes, by)


def joined_elements(a, b, trail, holes, by):
    """a, the type of a list or of events, becomes b: their elements have one type (COLL-74)."""
    if isinstance(b, Var) and b.listed is None:
        if one_alone(b) or occurs(b, a.listed):
            return False
        bind(b, 'listed', a.listed, trail)
        return True
    return b == ANY or getattr(b, 'name', 'List') in ('List', 'Events') and joined(a.listed, b.listed if isinstance(b, Var) else b.args[0], trail, holes, by)


def parts_of(typ):
    """A type and the types in it."""
    typ = resolved(typ)
    return [typ] + [part for a in getattr(typ, 'args', ()) for part in parts_of(a)]


def shape(typ):
    """Which raster this type is, one of RASTERS; '' for one value of the CPU, a hole too; None where that is open."""
    typ = resolved(typ)
    if isinstance(typ, Var):
        return '' if one_alone(typ) else None
    return typ.name if typ.name in RASTERS else ''


def in_a_body(typ):
    """The type as a GPU body takes it, where a value on the GPU counts as its texel (GPU-79), as a part of another type too."""
    whole = resolved(typ)
    if isinstance(whole, Var):
        return whole
    return in_a_body(whole.args[0]) if shape(whole) == 'GpuValue' else replace(whole, args=tuple(in_a_body(a) for a in whole.args))


def one_alone(v):
    """May only one value stand for this open type, no raster of them: a number, what sum or mean adds, or a list or events?"""
    return v.number or v.added or v.listed is not None


def bind(v, slot, value, trail):
    """Set one slot of a variable; the trail remembers what it held (undo)."""
    trail.append((v, slot, getattr(v, slot)))
    setattr(v, slot, value)


def undo(trail, mark):
    while len(trail) > mark:
        v, slot, old = trail.pop()
        setattr(v, slot, old)


def fits(a, b, trail):
    """Would the two types become one? Nothing changes."""
    mark = len(trail)
    ok = unify(a, b, trail)
    undo(trail, mark)
    return ok


def open_vars(t):
    """The types in t that nothing has fixed, in order."""
    t = resolved(t)
    if isinstance(t, Var):
        return [t] + [v for part in (t.texel, t.listed) if part for v in open_vars(part)]
    return [v for a in t.args for v in open_vars(a)]


def show_type(t):
    t = resolved(t)
    if isinstance(t, Var):
        return show_type(t.texel) if t.texel else f'(List {show_type(t.listed)})' if t.listed else '?'
    if t.name == 'Fn':
        return f"(Fn [{' '.join(show_type(a) for a in t.args[:-1])}] {show_type(t.args[-1])})"
    if t.args:
        return f"({t.name} {' '.join(show_type(a) for a in t.args)})"
    return t.name


NOWHERE = ('nowhere',)    # a path in which nothing lies


@dataclass
class Typing:
    """What the checker learns about the types of one program."""
    facts: object
    use_at: dict                                            # path -> the Use of the name there
    own: dict = field(default_factory=dict)                 # binding -> the type its expression or its place gives it
    wanted: dict = field(default_factory=dict)              # binding -> [(the type a use needs, the name there)]
    met: list = field(default_factory=list)                 # the same of the uses that are done with (meet_in)
    schemes: dict = field(default_factory=dict)             # binding -> function(use) giving a fresh type of a defop at each use (Z4)
    signatures: dict = field(default_factory=dict)          # binding -> the Signature of a defop
    callers: dict = field(default_factory=dict)             # binding -> function(call, typing) typing a call of a defop, a record or a case
    fns: set = field(default_factory=set)                   # the bindings of a let whose expression is a fn (FN-10)
    types: dict = field(default_factory=dict)               # path -> the type of the expression there
    literals: list = field(default_factory=list)            # (node, Var) for each number literal without a point
    later: list = field(default_factory=list)               # (ready, check): a check that waits until ready() says its type is known
    at_end: list = field(default_factory=list)              # checks that run once the uses of all names have met, before a literal nothing fixes is an Int (settle)
    found: dict = field(default_factory=dict)               # (code, line) -> Finding, one per line and code
    trail: list = field(default_factory=Trail)
    exempt: list = field(default_factory=list)              # paths of fn that nobody uses: what they leave open is no error (N1)
    spoiled: list = field(default_factory=list)             # the types of the names of which a use was wrong: it might have fixed what they leave open
    bound: dict = field(default_factory=dict)               # (place, index) -> the Binding of a name there
    starts: dict = field(default_factory=dict)              # path of a prev -> the type of its start value, as an earlier round found it (typing)
    next: dict = field(default_factory=dict)                # the same as this round finds it
    cells: list = field(default_factory=list)               # (the prev, type of its start value, of the cell, of what it writes) where the start value names something from outside
    vars: list = field(default_factory=list)                # every Var that says what leaves it open (left)
    main: object = None                                     # the type of the value of main
    given: dict = field(default_factory=dict)               # path -> what a call of a name of the library sees of the type there while it is typed (chapter 86)
    lifts: list = field(default_factory=list)               # (the call, its arguments) for each call that a raster may lift (lifted)
    sides: list = field(default_factory=list)               # (node, text, code) for each place where a (GpuValue T) met a T (expect), or a type has what the place needs only in a GPU body (lacking); chapter 66 says what is wrong
    unplaced: list = field(default_factory=list)            # the expressions whose place expects nothing (each_alone, miscalled)
    unseen: list = field(default_factory=list)              # the bindings with a use that is like a hole (of_name)
    holes: list = field(default_factory=list)               # the type of each hole and of what is like one (hole)
    ways: dict = field(default_factory=dict)                # path of what is like a hole -> the only types it may get (hole)
    here: tuple = NOWHERE                                   # path of the expression whose type it learns now, also in a check that waited (soon)
    places: dict = field(default_factory=dict)              # (code, line) -> path of the form whose parts do not fit there (report)
    codes: dict = field(default_factory=dict)               # path of an expression -> the code of its place (expect)
    hangs: dict = field(default_factory=dict)               # path of an expression whose type only what stands in a hole fixes -> the open type it had (settle)

    def binding(self, place, index):
        if not self.bound:
            self.bound.update({(b.place, b.index): b for b in self.facts.bindings})
        return self.bound.get((place, index))

    def var(self, line, number=False, use=None, left=None, added=False):
        v = Var(line, number, use, left=left, added=added)
        if left:
            self.vars.append(v)
        return v

    def hole(self, node, ways=None):
        """The type of a hole, or of what is like one: one type nothing has fixed. The other places fix it as they do
        any, and what is wrong with every type is a finding (TYPE-35); what is still open then, an expression there may fix (settle).
        ways: the only types it may get, where a word in the hole says which."""
        self.holes.append(self.var(node.line))
        out = self.holes[-1]
        if ways is not None:
            self.ways[node.path] = ways
            self.at_end.append(lambda: self.one_way(node, out, ways))
        return out

    def one_way(self, node, out, ways):
        """Once the uses of all names have met: this expression has one of these types; fits not each of them, it is one that does,
        and where none fits, that is wrong with the first."""
        fitting = [typ for typ in ways if fits(typ, out, self.trail)]
        if len(fitting) < len(ways):
            self.becomes((fitting or ways)[0], out, node)

    def report(self, code, line, text, node=None):
        self.found.setdefault((code, line), Finding(code, line, text))    # one per code and line (TYPE-21)
        self.places.setdefault((code, line), node.path[:-1] if node else self.here)

    def miscalled(self, node, text):
        """A call whose arguments do not fit the parameters is E-AUFRUF-01 (DEFOP-34); which of them is one too many,
        or stands in the place of a missing one, the checker does not know (FIND-16)."""
        self.report('E-AUFRUF-01', node.line, text)
        self.unplaced += node.items[1:]

    def expect(self, want, got, node, text, code='E-TYP-09', whole=True, beside=None):
        """A type is expected at the place of this expression, in the type got; is it another, that is a finding with the
        code of the place (TYPE-24), in the line where what gives the value begins (origin). What the place fixes
        remembers it: only when the uses of a name meet may turn out that the type is another (against). The two are the
        whole types unless whole says that they are a part, such as the elements (TYPE-38). beside: the expression it is
        compared with (alike)."""
        mark, given, met = len(self.trail), open_vars(got), self.trail.met
        self.codes[node.path] = code
        having = self.having(want, got, node) if whole else {}
        knew = {v for typ in (want, got) for v in open_vars(typ) if known_of(v)}
        if unify(want, got, self.trail):
            for v, slot, old in self.trail[mark:]:
                if slot != 'met' and not (v in knew and isinstance(v.to, Var)):     # one that knew as much learns nothing here
                    where, all_of_it = having.get(v, (node, False))
                    bind(v, 'by', (code, where, v in given, all_of_it, isinstance(v.to, Con), beside), self.trail)
            if self.trail.met is not met:
                self.sided(want, got, node, text, code)
            return True
        self.misplaced(want, got, node, text, code, whole)
        self.give_up(want, got)
        return False

    def together(self, given, text):
        """The type of a form that gives the value of one of these expressions, each (its type, the expression): they get it
        together (TYPE-04). Where they do not fit, only that is a finding, and the form fits every place (TYPE-25)."""
        whole, fit = given[0][0], True
        for got, node in given[1:]:
            fit = self.expect(whole, got, node, text) and fit
        return whole if fit else ANY

    def sided(self, want, got, node, text, code='E-TYP-09'):
        """A (GpuValue T) met a T at this place (sides)."""
        self.sides.append((node, f'{text}: erwartet {show_type(want)}, ist {show_type(got)}', code))

    def lacking(self, text, node, inside):
        """A type lacks what this place needs. Has it this inside a GPU body, where a value on the GPU is one of its texel, the
        place says whether that is a finding (sides); so it does where only the library knows what holds there (None)."""
        if inside is False:
            self.report('E-TYP-12', node.line, text)
            return
        self.sides.append((node, text, 'E-TYP-12'))
        if inside is None:
            self.sides.append((node, text, 'library'))

    def one_texel(self, got, node, text):
        """The type of this value where a T stands: of a value on the GPU its T, and that is one of the sides."""
        whole = resolved(got)
        if shape(whole) != 'GpuValue':
            return whole
        self.sided(whole.args[0], whole, node, text)
        return resolved(whole.args[0])

    def having(self, want, got, node):
        """The open types in these two, each with the expression that has it, and whether it is the whole type of that
        expression: of a fn written out what is open in its result is had by the last expression of its body (TYPE-37)."""
        want, got = resolved(want), resolved(got)
        whole = [v for v in (want, got, *(resolved(x.texel) for x in (want, got) if isinstance(x, Var))) if isinstance(v, Var)]
        found = {v: (node, v in whole) for typ in (want, got) for v in open_vars(typ)}
        fn = self.blamed(node)[0]
        if is_fn(fn, self) and is_function(want) and is_function(got):
            found.update(self.having(want.args[-1], got.args[-1], fn.items[-1]))
        return found

    def misplaced(self, want, got, node, text, code, whole=True):
        """The finding that the type of this expression is not the one its place expects, or the two as parts of these types;
        of a fn whose parameters fit, it is the finding of its result, at the last expression of its body (TYPE-37)."""
        node, code = self.blamed(node, code)
        a, b = resolved(want), resolved(got)
        if whole and is_fn(node, self) and is_function(a) and is_function(b) and fits(fn_type(a.args[:-1], ANY), fn_type(b.args[:-1], ANY), self.trail):
            return self.misplaced(a.args[-1], b.args[-1], node.items[-1], text, code)
        code = mismatch(want, got, code) if whole else code
        self.report(code, node.line, f'{text}: erwartet {show_type(want)}, ist {show_type(got)}{by_entries(code, got)}', node)

    def listed(self, element, node):
        """The type of what a pure operator of the library takes for a list: a list of these elements or events (COLL-74);
        where nothing else says which of the two, a list."""
        v = self.var(node.line)
        v.listed = element
        self.at_end.append(lambda: unify(v, list_type(element), self.trail))
        return v

    def origin(self, node):
        """The expression that is wrong where this one does not fit its place (blamed)."""
        return self.blamed(node)[0]

    def blamed(self, node, code='E-TYP-09'):
        """The expression that gives the value of this one, and the code of its place: of a form with a body the last
        expression of the body (TYPE-28); of a parameter of a fn whose type came from outside, the argument or the name
        that brought it (TYPE-32)."""
        while (is_call(node) and node.items[0].text in ('let', 'do', 'reset-when', 'every-when', 'every')
               and node.items[0].path not in self.use_at):
            node = node.items[-1]
        by = self.brought(node)
        return (node, code) if by is None else self.blamed(by[1], by[0])

    def brought(self, node):
        """The place (Var.by) that gave this parameter of a fn its type from outside the fn: the argument of a call or the name
        of the fn where a fn is expected; None where the body gave it or the place where the fn itself stands, or where this
        is no such parameter."""
        use = self.use_at.get(node.path)
        if not is_name(node) or '.' in node.text or use is None or use.binding is None or use.binding not in self.own:
            return None
        form, by = node_at(self.facts, use.binding.place), fixed_by(self.own[use.binding])
        if by is None or not is_call(form) or form.items[0].text != 'fn':
            return None
        return None if lies_in(by[1].path, form.path) else by

    def against(self, own, want, node, part=False):
        """A type that something had before it was known turns out to be another: a finding of the place that fixed it
        (expect), or at the node where no place did; of two functions each parameter and the result by itself. What it
        returns: the pairs of types that did fit, and the types of which nothing more is fixed after the finding."""
        by, want, own = fixed_by(want) or (None if part else fixed_by(want, one_alone)), resolved(want), resolved(own)
        if by is None and isinstance(own, Con) and isinstance(want, Con) and own.name == want.name == 'Fn' and len(own.args) == len(want.args):
            held, dropped = [], []
            for a, b in zip(own.args, want.args):
                more = ([(a, b)], []) if unify(a, b, self.trail) else self.against(a, b, node, part=True)
                held, dropped = held + more[0], dropped + more[1]
            return held, dropped
        code, place, given, whole = by[:4] if by else (self.codes.get(node.path, 'E-TYP-09'), node, True, True)
        if by and by[5] and not given and many(own) and not many(want):
            place, given = by[5], True                    # in a comparison the collection is wrong, not the element beside it (TYPE-27)
        wanted, is_ = (want, own) if given else (own, want)
        self.misplaced(wanted, is_, place, text_of(place), code, whole)
        for v in [v for v, slot, _ in self.trail if by and slot != 'met' and v.by is by]:
            bind(v, 'to', ANY, self.trail)                # what the place with this finding fixed, nothing else fixes (TYPE-20)
        return [], [want, own]

    def becomes(self, typ, out, node):
        """The type of this expression is known now; out stood for it until now."""
        by, met = fixed_by(out), self.trail.met
        if not unify(typ, out, self.trail):
            self.give_up(*self.against(typ, out, node)[1])
        elif self.trail.met is not met:
            code, place = by[:2] if by else ('E-TYP-09', node)
            self.sided(out, typ, place, text_of(place), code)

    def soon(self, check, ready):
        """A check that needs a type: now, if ready says the type is known, else once it is (waiting)."""
        if ready():
            check()
        else:
            self.later.append((ready, check, self.here))

    def known(self, typ, check):
        """A check that needs this type: once it is no open variable (soon)."""
        self.soon(check, lambda: not isinstance(seen(typ, self), Var))

    def give_up(self, *types):
        """After a finding, what is still open in these types is fixed by nothing else: no second finding follows from it."""
        for typ in types:
            for v in open_vars(typ):
                if v.listed is None:                      # else a list or events: what its elements are, is not open
                    unify(v, ANY, self.trail)


def is_function(typ):
    typ = resolved(typ)
    return isinstance(typ, Con) and typ.name == 'Fn'


def is_fn(node, t):
    """Is this a fn written out?"""
    return is_call(node) and node.items[0].text == 'fn'


def by_entries(code, got):
    """What a map where a collection is expected should be instead (DATA-16)."""
    return '; (entries m) gibt ihre Einträge' if code == 'E-TYP-07' and getattr(resolved(got), 'name', None) == 'Map' else ''


def is_layers(typ):
    """Is this the type of the record of rasters that draw gives with :depth true (DRAW-48)?"""
    typ = resolved(typ)
    return isinstance(typ, Con) and typ.name == LAYERS


def many(typ):
    """Is this a list, a pool or events, also where the place takes a raster too (Var.texel) or a list as well as events?"""
    typ = resolved(typ)
    return typ.name in ('List', 'Pool', 'Events') if isinstance(typ, Con) else typ.listed is not None or typ.texel is not None and many(typ.texel)


def mismatch(want, got, code):
    """The code of a type that does not fit: an element where a list or a pool is expected (E-TYP-07), a collection where
    an element is expected (E-TYP-06), otherwise code, also an element where events are expected (STATE-33) and a
    collection where a function is (TYPE-38).
    A code of its own at the place, such as E-TYP-08 before the last expression, comes first."""
    if code != 'E-TYP-09':
        return code
    if many(want) and not many(got):
        return code if getattr(resolved(want), 'name', '') == 'Events' else 'E-TYP-07'
    return 'E-TYP-06' if many(got) and not many(want) and not is_function(want) else code
```

Passen zwei Typen nicht zueinander, bleibt vom Versuch nichts: Was dabei schon eins geworden war, trennt der Prüfer wieder, und was in beiden noch offen ist, legt danach nichts anderes mehr fest (`give_up`). So folgt aus einem Fehler kein zweiter Befund in einer anderen Zeile ([[TYPE-20]]). Hier passt der `fn` nicht zu `(Fn [Float] Float)`, denn er gibt einen `Bool` ([[TYPE-37]]). Dass `v` dabei schon `Float` geworden war, gilt nicht, und `(= v true)` in Zeile 3 bekommt keinen Befund:

```fuga finding=E-TYP-09@2
(defop zweimal [(f (Fn [Float] Float)) (x Float)] -> Float (f (f x)))
(zweimal (fn [v] (if true false
                   (= v true))) 1.0)
```

Der Befund nennt beide Typen; was offen ist, zeigt er als `?`:

```pycon
>>> facts = gather(read('(defop zweimal [(f (Fn [Float] Float)) (x Float)] -> Float (f (f x)))\n(zweimal (fn [v w] false) 1.0)'))
>>> [f.text for f in typing(facts).found.values()]
['ein Argument von zweimal: erwartet (Fn [Float] Float), ist (Fn [? ?] Bool)']
```

Ein Typ enthält sich nicht selbst (`occurs`). `[x [x]]` verlangte von `x`, eine Liste von `x` zu sein; so passen die zwei Gebräuche von `x` nicht zusammen (`E-TYP-10`). Der erste macht `x` zu einer Liste, und die `1` in `(f 1)` ist keine ([[COLL-27]]):

```fuga finding=E-TYP-10@1,E-TYP-07@2
(let [f (fn [x] (count [x [x]]))]
  (f 1))
```

Auch die Texel eines Rasters enthalten sich nicht. Beide Seiten von `=` könnten hier Raster sein ([[RASTER-30]]), und `y` wäre dann aus `(Option …)` von sich selbst:

```fuga finding=E-TYP-10@1
(let [f (fn [y] (= y (Some y)))] 1)
```

Ebenso, was ein Körper auf der GPU gibt, denn auch dort steht ein Texel oder ein Raster aus solchen ([[GPU-79]]). `(b (b x))` gibt, was `x` ist, und in `(x w)` nähme `x` etwas, das ein `x` gibt:

```fuga finding=E-TYP-09@1,E-GPU-04@2,E-TYP-09@3
(let [x (fn [a] (or-else (generate (pixels 2 1) a) 1))
      w (fn [b] (b (b x)))]
  (x w))
```

Was nicht mehr auf einen Typ wartet, prüft der Prüfer, bevor die Gebräuche sich treffen. Hier steht der Befund an der `1`, denn sie ist keine Sammlung, und aus ihm folgt keiner an `(x x)` und keiner am `not` ([[TYPE-30]]):

```fuga finding=E-TYP-07@1
(not (filter 1 (fn [x] (x x))))
```

Jeder Ausdruck bekommt seinen Typ, wie `scan` in [[20-expressions]] ihn liest: ein Zahlliteral ohne Punkt einen Typ, für den nur `Int` oder `Float` stehen kann ([[NUM-08]]), ein Name den Typ, den dieser Gebrauch braucht, eine Form oder eine Operation eines späteren Kapitels den, den ihr Eintrag in `TYPERS` sagt, ein Operator aus [[20-expressions]] den seiner Signatur ([[NUM-05]] bis [[NUM-09]]; `not` nimmt einen `Bool`, wie das Dokument zu [[ADR-0063]] am Beispiel `(if true 1 (not 3))` von [[IF-03]] sagt). `=` und `<` vergleichen zwei Werte eines Typs; steht eine Sammlung neben einem Element, ist es `E-TYP-06` ([[COLL-03]]), in der Zeile der Sammlung ([[TYPE-27]]). `<` vergleicht Zahlen ([[NUM-07]]); an Funktionen ist es wie `=` `E-FUNKTION-04` ([[FN-27]]); was es an einem anderen Typ tut, etwa an `Bool`, an einer Liste oder einem Pool, sagt `Ord` der Bibliothek, und dort hält das Modell an `library` an. An einer Typvariable braucht `=` das Interface `Eq` und `<` das Interface `Ord`; nennt `:where` es nicht, ist das `E-TYP-13` am `defop` ([[IFACE-15]], [[IFACE-16]], [[NR-95]]). Ein Name, den nichts bindet, hält das Modell an `library` an, in jedem Zweig ([[ADR-0063]], F4). Ob ein Typ `=` hat und welches Feld ein Typ hat, prüft der Prüfer erst, wenn er den Typ kennt (`later`).

Trifft der Typ eines Zahlliterals auf einen, den noch nichts festlegt, kann auch für diesen nur `Int` oder `Float` stehen. Hier steht `y` im `if` neben der `1`, und `(g true)` passt nicht:

```fuga finding=E-TYP-09@2
(let [g (fn [y] (if true 1 y))]
  (g true))
```

Steht die Liste als Name in einer anderen Zeile als der Operator, steht der Befund am Namen:

```fuga finding=E-TYP-06@2
(let [xs [1 2]]
  (= xs
     1))
```

```python
TYPERS = {}               # head -> function(node, typing) giving the type of a form or of an operation of a later chapter


def typer(*heads):
    def register(fn):
        for head in heads:
            TYPERS[head] = fn
        return fn
    return register


def type_of(node, t):
    """The type of one expression; it notes what it learns on the way."""
    if node.path in t.given:
        return t.given[node.path]
    parts, outside, t.here = t.facts.notes.get('apart', {}).get(node.path), t.here, node.path
    if parts is not None:
        each_alone(parts, t)
    got = t.types[node.path] = typed(node, t) if parts is None else t.hole(node)
    t.here = outside
    return got


def typed(node, t):
    if is_number(node):
        if '.' in node.text:
            return FLOAT
        v = t.var(node.line, number=True)                 # Int, unless a Float is expected (NUM-08)
        t.literals.append((node, v))
        return v
    if is_bool(node):
        return BOOL
    if is_string(node):
        return STRING
    if is_keyword(node):
        return KEYWORD
    if leaf_written(node) is not None:
        return Con(leaf_written(node)[0])
    if is_name(node) or begins_with_name(node):
        return of_name(node, t)
    if is_call(node) and is_name(node.items[0]):
        return of_call(node, t)
    if isinstance(node, Seq) and node.open in BRACKETS and node.open in TYPERS:
        return TYPERS[node.open](node, t)
    if is_call(node) and is_blank(node.items[0]):         # an operator that is not chosen yet may take any arguments (HOLE-03)
        t.holes += [type_of(a, t) for a in node.items[1:] if not taken_as_written(a, t)]
    hole = t.hole(node)                                   # also of what stops the checker already (scan)
    if 'expected' in t.facts.notes:                       # which type its place expects (HOLE-02)
        t.facts.notes['expected'][node.path] = hole
        t.facts.notes.setdefault('raised', []).append(hole)
    return hole


def taken_as_written(node, t):
    """Is this the bare name of a type or a case? A name such as list, is or became? takes one as it stands, and a hole at
    the head of the call may still become that name (FIND-17)."""
    use = t.use_at.get(node.path) if is_name(node) else None
    home = node_at(t.facts, use.binding.place) if use is not None and use.binding is not None else None
    return use is not None and use.name in (*BARE, *KNOWN) if home is None else is_call(home) and text_of(home.items[0]) in ('defrecord', 'defenum')


def of_name(node, t):
    """A name, or a field path that begins with one (LET-07): its type, with what is open in it open for this use until
    the uses meet."""
    use = t.use_at[node.path]
    if use.binding is None and use.name in BARE:
        return BARE[use.name](node, t)
    if use.binding is None and use.name in GIVEN:
        return fields_of(node, GIVEN[use.name], t)
    if use.binding is None and (got := next((g for g in (typed(node, t) for typed in UNBOUND) if g is not None), None)) is not None:
        return got
    if use.binding is None:
        leave_open(t.facts, 'library', f'Name {use.name} in Zeile {node.line}')    # F4: in every branch
        return t.hole(node)
    if like_a_hole(use, t):
        t.unseen.append(use.binding)
        return t.hole(node) if misdefined(use, t) else ANY    # else its own finding says all of it (TYPE-36)
    if use.binding in t.own and resolved(t.own[use.binding]) == ANY:
        t.wanted.setdefault(use.binding, [])             # the name is used (unused)
        return fields_of(node, resolved(t.own[use.binding]), t)    # what only the library knows
    if use.binding in t.schemes:
        got = t.schemes[use.binding](node)
    else:
        got = copied(t.own[use.binding], {}) if use.binding in t.own else t.var(node.line, use=use.binding)
        t.wanted.setdefault(use.binding, []).append((got, node))
    return fields_of(node, got, t)


def like_a_hole(use, t):
    """A use of a name whose type says nothing: its fault is reported elsewhere (TYPE-23, FIND-12)."""
    return (use.how == 'forward' and not use.in_prev or use.how == 'unseen' or circled(use.binding, t) or bound_twice_there(use.binding, t)
            or of_no_use(use, t))


def of_no_use(use, t):
    """Is this the name of a definition that is like a hole (FIND-12), and not one that a let or a parameter gives?"""
    holes = t.facts.notes.get('like-holes', ())
    return (use.name in holes or use.path in holes) and (use.binding is None or use.binding.index is None or use.binding in t.schemes)


def incomplete(node, facts, but=()):
    """Does something compute in this node, also in the operators it calls, that is like a hole (FIND-03, FIND-12)? Then
    nothing can be missing in it. What a part at one of the places of but calls does not count."""
    places = reached([node.path], facts, but)
    return any(lies_in(path, place) for place in places for path in
               [*facts.notes.get('apart', {}), *facts.notes.get('unread-signs', ()), *(u.path for u in facts.uses if of_no_use(u, typing(facts)))])


def misdefined(use, t):
    """Does this use a name whose one definition is not written as it must be (FIND-12)?"""
    return (use.binding in t.schemes or use.binding.index is None) and use.name not in t.facts.notes.get('two-definitions', ())


def circled(b, t):
    """Does this binding lie on a circle of bindings that need each other within one tick?"""
    if 'circled' not in t.facts.notes:
        t.facts.notes['circled'] = {id(b) for circle in circles(t.facts) for b in circle}
    return id(b) in t.facts.notes['circled']


def bound_twice_there(b, t):
    """Does the same let, for-each or pattern, or the same list of parameters, bind the name more than once?"""
    if b is None or b in t.schemes:                      # nothing binds it, or a definition on the top level, such as a case of an enum
        return False
    return sum(o.name == b.name and o.place == b.place and o.index is not None for o in t.facts.bindings) > 1


def fields_of(node, got, t):
    """After the name, the fields of a field path, one after the other."""
    for name in node.text.split('.')[1:]:
        got = field_type_of(got, name, node, t)
    return got


FIELD_TYPES = [lambda typ, name, node, t: t.var(node.line, left=WAITS) if typ == NEW else None]    # functions(type, name, node, typing) -> the type of the field, None where they do not know the type (chapter 56)


def field_type_of(got, name, node, t):
    """The field of a value: it waits until the type of the value is known. Of a raster it is the raster of that field of
    its texels (RASTER-08, RASTER-81)."""
    out = t.var(node.line, left=WAITS)
    t.facts.notes.setdefault('field-of', []).append((got, out, name, node))

    def check():
        whole = seen(got, t)
        texel = seen(whole.args[0], t) if shape(whole) else whole
        for find in FIELD_TYPES:
            typ = find(texel, name, node, t)
            if typ is not None:
                t.becomes(Con(whole.name, (typ,)) if shape(whole) else typ, out, node)
                return
        if texel != ANY:
            t.report('E-TYP-11', node.line, f'{show_type(whole)} hat kein Feld {name}')
        t.give_up(out)
    t.soon(check, lambda: not isinstance(seen(got, t), Var) and not (shape(got) and isinstance(seen(resolved(got).args[0], t), Var)))
    return out


def of_call(node, t):
    """A call: mirrors scan in 20-expressions, which knows what the head means."""
    text = node.items[0].text
    head = t.use_at.get(node.items[0].path)
    if head is None:                                      # a form, an operation of a later chapter, or a stop of scan
        if text in TYPERS and text in SCANNERS:
            return TYPERS[text](node, t)
        return t.hole(node)
    if head.binding in t.callers and not like_a_hole(head, t):
        return t.callers[head.binding](node, t)
    args = [type_of(a, t) for a in node.items[1:]]
    if head.binding is None:
        return operator(text, node, args, t)
    return called(of_name(node.items[0], t), args, node, t)


def called(f, args, node, t):
    """The call of a name bound to a function: each argument has the type of its parameter; another number is
    E-AUFRUF-01 (DEFOP-34), and what is no function E-TYP-09 at the name."""
    head, whole, result = node.items[0], resolved(f), t.var(node.line, left='call')
    if not (isinstance(whole, Con) and whole.name == 'Fn'):
        return result if t.expect(fn_type(args, result), whole, head, f'der Aufruf von {head.text}') else ANY
    *params, given = whole.args
    if len(params) != len(args):
        t.miscalled(node, f'{head.text} hat {len(params)} Parameter')
        t.give_up(whole)
        return given
    for want, got, a in zip(params, args, node.items[1:]):
        t.expect(want, got, a, f'ein Argument von {head.text}')
    return given


OPERATOR_TYPES = {}       # head -> function(head, node, args, typing) giving the type of a call of an operator the library types itself (chapter 73)


def takes(count, n):
    """Does an operator that takes count arguments take n? count is a number, or (least, None) for that many or more."""
    return n == count if isinstance(count, int) else n >= count[0]


ALWAYS = {'not': BOOL, '=': BOOL, '<': BOOL, 'mod': INT}    # head -> the type of its calls, whatever their arguments are (chapter 73 adds the library's)


def any_of(args, t):
    """Has one of these arguments, now that it is known, any type? Then the checker checks no further, and what that one
    turns out to be may fix the others (settle)."""
    unknown = any(seen(a, t) == ANY for a in args)
    if unknown:
        t.holes += args
    return unknown


def always(head, args, t):
    """The type of a call with a finding (TYPE-30): what the rule of its name says whatever the arguments are, else any;
    any too beside any type and beside a hole."""
    holes = [resolved(h) for h in t.holes]
    holes += [resolved(h.texel) for h in holes if isinstance(h, Var) and h.texel]
    unknown = [ANY] + [h for h in holes if isinstance(h, Var)]    # one whose type is known is like any expression of that type
    return ANY if any(seen(a, t) in unknown for a in args) else ALWAYS.get(head, ANY)


def operator(head, node, args, t):
    """A call of an operator of chapter 20, over rasters too: its type as if each were one of its texels, lifted
    (RASTER-30)."""
    return per_texel(of_texels(head, node, [texel_view(a, t) for a in args], t), args, node, t)


def of_texels(head, node, args, t):
    """The operators of chapter 20 (NUM-05 to NUM-09): + - * / on two numbers of one type, mod on two Int, < and =
    on two values of one type, < on numbers and = where the type has it, not on a Bool (IF-03 in ADR-0063). How many
    arguments each takes, the library says (chapter 73); another number is E-AUFRUF-01 (DEFOP-34)."""
    if not takes(OPERATORS[head][0], len(args)):
        t.miscalled(node, f'{head} mit {len(args)} Argumenten')
        return always(head, args, t)
    if head in ('not', 'mod'):
        return each_of(ALWAYS[head], args, node, t)
    if any_of(args, t):
        return ANY
    if head in OPERATOR_TYPES:
        return OPERATOR_TYPES[head](head, node, args, t)      # + - * / the library types (chapter 73)
    both = alike(args, node, t)                           # = and <
    if both is not None:
        (equality if head == '=' else ordering)(both, node, t)
    return BOOL


def texel_view(typ, t):
    """The type a texel operator sees of a value: of a raster that of its texels, of any other value its own. Where the
    type is open, the value may still be either (Var.texel)."""
    whole = seen(typ, t)
    if shape(whole):
        return whole.args[0]
    if not isinstance(whole, Var) or one_alone(whole):
        return typ
    if whole.texel is None:
        bind(whole, 'texel', Var(whole.line, False, whole.use, of=whole.of), t.trail)
    return whole.texel


def off_gpu(typ, t):
    """The type of a value of the CPU, and of one on the GPU that of its texel, for a GPU body does not tell them apart (GPU-79)."""
    whole = seen(typ, t)
    return seen(whole.args[0], t) if shape(whole) == 'GpuValue' else whole


def one_or_raster(line, texel, near=True):
    """The type of a place that takes a value of the CPU or one on the GPU, and without near a texture or a volume too,
    with texels of this type."""
    return Var(line, False, texel=texel, near=near)


def per_texel(result, args, node, t):
    """The type of this call, whose value for one texel each has the type result: a raster where an argument is one, and
    of its dimensions, for another raster beside it has as many or none (RASTER-26)."""
    items = [a for a in node.items[1:] if not is_keyword(a)]
    if all(shape(a) == '' for a in args):
        return result
    out = t.var(node.line, left=WAITS)
    out.texel = result
    t.lifts.append((node, items))

    def widest():
        return max((shape(a) or '' for a in args), key=(('',) + RASTERS).index)

    def check():
        if widest() in ('Texture', 'Volume') or not any(seen(a, t) == ANY for a in args):
            t.becomes(Con(widest(), (result,)) if widest() else result, out, node)
        elif shape(out) is None:                          # a hole may be a raster, but no number; what is known of the texels stays
            bind(resolved(out), 'to', ANY, t.trail)
    t.soon(check, lambda: widest() in ('Texture', 'Volume') or all(shape(a) is not None for a in args))
    return out


def each_of(want, args, node, t, result=None):
    """A call whose every argument has this type, whatever stands beside it; its own type is result, or the same. Beside
    any type it has any type."""
    unknown = any(seen(got, t) == ANY for got in args)
    for got, a in zip(args, node.items[1:]):
        t.expect(want, got, a, node.items[0].text)
    return ANY if unknown else result or want


def alike(args, node, t):
    """The two arguments have one type: where they have not, the later one is wrong, or the collection that stands beside
    an element, which is E-TYP-06 (TYPE-27, COLL-03); None then, else their type."""
    (first, a), (second, b) = sorted(zip(args, node.items[1:]), key=lambda arg: getattr(seen(arg[0], t), 'name', '') in ('List', 'Pool'))
    return first if t.expect(first, second, b, node.items[0].text, beside=a) else None


EQUALITY = []             # functions(type, node, typing) -> True where the type has =, False where not, ONLY_LIBRARY where only the library knows, None for a type not theirs (chapters 56, 59)
ONLY_LIBRARY = 'library'


def has_equality(whole, node, t):
    """Does a type have =? The types IFACE-01 names do, a function and Unit do not (N19), what a later chapter knows
    it says (EQUALITY); None where only the library knows, as at a pool (IFACE-12)."""
    if whole in (INT, FLOAT, BOOL, STRING, KEYWORD, ID, ANY):
        return True
    for has in EQUALITY:
        answer = has(whole, node, t)
        if answer is not None:
            return None if answer == ONLY_LIBRARY else answer
    if whole.name == 'Pool':
        return None
    return False                                          # Fn, Unit (N19), a type variable without :where


def note_yes(interface, answer, whole, node, t):
    """Notes each place where a type has the interface asked of it, for chapter 66; the answer stays as it is."""
    if answer:
        t.facts.note('has', (interface, whole, node))
    return answer


ORDER = []                # functions(type, node, typing) -> True where the type has < or where they report what it does there (chapters 59, 73, 75)


def ordering(typ, node, t):
    """< compares two values of a type with Ord (ORDER: chapters 59, 73, 75), never two functions (FN-27); at any other
    type it is E-TYP-12 (IFACE-22)."""
    def check():
        whole = seen(typ, t)
        if whole.name == 'Fn':
            t.report('E-FUNKTION-04', node.line, 'Funktionen haben kein <')     # FN-27: functions are not compared
        elif whole != ANY and not ordered(whole):
            t.lacking(f'{show_type(whole)} hat kein <', node, ordered(in_a_body(whole)))

    def ordered(whole):
        return any(answer(whole, node, t) for answer in ORDER)
    t.soon(check, lambda: compared(seen(typ, t)))


def compared(whole):
    """Is of this type known what = and < need of it: at most a number in it is still open?"""
    return not isinstance(whole, Var) and (whole.name == 'Fn' or all(v.number for v in open_vars(whole)))


def equality(typ, node, t):
    """= needs a type that has = (IFACE-01): the type waits until it is known."""
    def check():
        whole = seen(typ, t)
        if whole.name == 'Fn':
            t.report('E-FUNKTION-04', node.line, 'Funktionen haben kein =')
            return
        answer = equal(whole)
        if answer is None:
            leave_open(t.facts, 'library', f'= an {show_type(whole)} in Zeile {node.line}')
        elif not answer:
            t.lacking(f'{show_type(whole)} hat kein =', node, equal(in_a_body(whole)))

    def equal(whole):
        return note_yes('Eq', has_equality(whole, node, t), whole, node, t)
    t.soon(check, lambda: compared(seen(typ, t)))
```

Ein Name, der vor seiner Bindung steht, auf einem Kreis liegt oder zweimal gebunden ist, hat schon seinen Befund ([[LET-03]], [[CYCLE-01]], [[LET-02]]); sein Typ sagt nichts weiter, und kein Befund der Typen kommt dazu ([[TYPE-23]]). Hier verlangte `(if a 1 2)` von `a` einen `Bool`, obwohl `a` ein `Int` ist:

```fuga finding=E-KAUSAL-01@1
(let [a (count [b 1])
      b (if a 1 2)] a)
```

Ein Körper ist eine Folge von Ausdrücken, und jeder vor dem letzten hat den Typ `Unit` ([[LET-12]]). Am Ende treffen sich die Gebräuche jedes Namens mit seinem eigenen Typ ([[TYPE-02]]); passt einer nicht, steht der Befund an seiner Stelle, und passt er nur zum Ausdruck des Namens, nicht zu einem Gebrauch, der im Text davor steht, ist es `E-TYP-10` ([[TYPE-03]], [[TYPE-22]], [[FN-10]]). Ein Gebrauch, der auf etwas trifft, das nur die Bibliothek kennt, legt dabei nichts fest, und was am Ende noch an einem Loch hängt, bleibt offen, denn ein Ausdruck dort legt es fest ([[TYPE-35]]). Weiß der Prüfer von einem solchen Wert aus einem GPU-Körper schon, welchen Typ sein Texel hat, und nur nicht, auf welcher Seite er liegt, bekommt jeder Ausdruck daneben, der auf beiden Seiten denselben Typ hätte, diesen Typ: ein Literal, ein Feld und auch der Typ, nach dem ein Aufruf seine Instanz oder einen Operator des Programms nimmt (`on_both_sides`, [[TYPE-06]]); was auf beiden falsch ist, meldet er ([[FIND-18]]). Ein Zahlliteral, dessen Typ dann noch offen ist, ist ein `Int` ([[NUM-08]]); was danach noch offen ist, ist `E-TYP-01` ([[TYPE-13]]), einmal je Typ, der offen bleibt ([[TYPE-29]]).

```python
def body_type(body, t):
    """A body: each expression before the last has the type Unit (LET-12); its type is that of the last."""
    for e in body[:-1]:
        t.expect(UNIT_TYPE, type_of(e, t), e, f'{text_of(e)} steht vor dem letzten Ausdruck eines Körpers', 'E-TYP-08')
    return type_of(body[-1], t) if body else ANY


DECLARE = []              # functions(typing) that note the signatures, the fields and the cases the program defines
DEFINE = []               # functions(typing) that type the bodies of the definitions on the top level
GIVEN = {}                # name -> the type of a name the language gives and no let binds (60-islands: tick-rate)
BARE = {}                 # name -> function(node, typing) typing a name the language gives where it stands alone, such as a case of the library (chapter 73)
LIBRARY_VALUES.append(BARE)
UNBOUND = []              # functions(node, typing) -> the type of the bare name of an operator of the library, None where the model does not know it (chapter 73)
AT_LAST = []              # functions(typing) that say what is wrong once all types are known (chapter 66)
LEFT_OPEN_BY = []         # functions(typing) -> the notes with which one more round knows what this one leaves open; none where none would (chapter 61)


def typing(facts):
    """The types of the program, once for all rules: (findings, the number literals that are Float). The start value alone
    types a cell (PREV-07); where it names something, its type is known only at the end of a round, and the next round
    types the program with it, until none changes; then the same with what the rounds so far leave open and only one more
    can tell (LEFT_OPEN_BY). The last round is the one that holds."""
    if 'typing' not in facts.notes:
        left, notes, more = len(facts.undetermined), notes_copy(facts.notes), True
        t = one_round(facts, {})
        while more:
            for _ in t.cells:                           # a round finds the type of one more start value, or none changes
                if t.next != t.starts:
                    t = round_after(t, left, notes)
            more = {key: told for ask in LEFT_OPEN_BY for key, told in ask(t).items()}
            if more:
                notes |= more
                t = round_after(t, left, notes)
        facts.notes['untyped'] = notes                    # for one who types the program anew (HOLE-02)
    return facts.notes['typing']


def round_after(t, left, notes):
    """One more round, with the start values this one found: of its stops and its notes nothing stays."""
    del t.facts.undetermined[left:]
    t.facts.notes = notes_copy(notes)
    return one_round(t.facts, t.next)


def notes_copy(notes):
    """The notes as they are before a round, which adds to them and changes them."""
    return {key: entries.copy() if isinstance(entries, (list, dict, set)) else entries for key, entries in notes.items()}


def typed_again(first, more):
    """The types of the same program in a further typing, which these notes tell what it reads otherwise."""
    facts = first.facts
    return typing(replace(facts, notes=notes_copy(facts.notes['untyped']) | more, undetermined=[]))


def one_round(facts, starts):
    t = facts.notes['typing'] = Typing(facts, {use.path: use for use in facts.uses}, starts=starts)
    for step in DECLARE + DEFINE:
        step(t)
    main = t.main = body_type(expressions(facts.top), t)
    for body in facts.notes.get('bodies', []):         # the bodies of the other islands, each a body like main (60-islands)
        body_type(body, t)
    settle(t)
    for say in AT_LAST:
        say(t)
    if isinstance(resolved(main), Con) and resolved(main).name == 'Fn':    # FN-32
        t.report('E-FUNKTION-02', expressions(facts.top)[-1].line, f'der Wert von main ist eine Funktion, {show_type(main)}')
    elif has_function(main) and not t.found:            # a function inside it, where the checker finds no error (box in chapter 50)
        leave_open(facts, 'function-inside', f'im Wert von main steckt eine Funktion, {show_type(main)}')
    return t


def closed(typ, t):
    """Is the type known, so far as a cell needs it: whole, or a function in it, which no cell holds (FN-27)?"""
    return has_function(seen(typ, t)) or not open_vars(seen(typ, t))


def settled(typ):
    """Does the next round type a cell with this type of its start value? One with a hole in it does not count, for a
    finding of this round may have left the hole (give_up); a function does."""
    return has_function(typ) or '?' not in show_type(typ)


def whole(typ, t):
    """The type for another round, with a hole for what is open in it, and NUMBER for an open number."""
    typ = seen(typ, t)
    if isinstance(typ, Var):
        return NUMBER if typ.number else ANY
    return replace(typ, args=tuple(whole(a, t) for a in typ.args))


def from_before(typ, line, t):
    """What an earlier round found of a start value, with an open number for each NUMBER in it."""
    if isinstance(typ, Var) or typ == NUMBER:
        return t.var(line, number=typ == NUMBER)
    return replace(typ, args=tuple(from_before(a, line, t) for a in typ.args))


def final_type(node, t):
    """The type of the expression at this node, with what stands in it as far as it is known; a hole where none was asked for."""
    def closed(typ):
        typ = resolved(typ)
        return typ if isinstance(typ, Var) else Con(typ.name, tuple(closed(a) for a in typ.args))
    return closed(t.types.get(node.path, ANY))


NUMBERS = []              # functions(typing): the literals that are Int before the others are (chapter 84)
FAILING = []              # functions(typing, types, waits, free): what a failure in these types and in the calls that wait for one is where nothing else says it, not even an expression in a hole, as of the types in free (chapter 88)


def fields_meet(t):
    """The same field of one value has one type at each use, also where nothing says which value it is (TYPE-35): it is like
    a name of its own, whose uses meet once those of the names have. It stands where the name of its first use does."""
    todo = [e for e in t.facts.notes.get('field-of', []) if e[3].path in t.use_at]
    outs = {id(out) for got, out, name, node in todo}
    own = {id(got): t.own.get(t.use_at[node.path].binding, got) for got, out, name, node in todo if id(got) not in outs}      # what a use of a value was -> the type of all its uses, of a field too, of which there may be a field again
    while todo:
        whole = [known_as(got, own) for got, out, name, node in todo]
        first, (*_, name, node) = whole[0][0], todo[0]
        one = resolved(first.texel) if isinstance(first, Var) and first.texel else first      # the value, or that of a raster
        known = only_waits(first, t) and first not in map(resolved, [*t.holes, *t.facts.notes.get('of-any-type', [])])      # what comes of another type says more once that one is known
        same = [k == 0 or any(a is b for a in way for b in whole[0]) and e[2] == name for k, (way, e) in enumerate(zip(whole, todo))]      # also of another name for it, which a GPU body leaves for itself (on_either_side)
        possible = [typ for typ in with_field(name, node, t) if fits(one, typ, t.trail)] if isinstance(one, Var) else []
        if isinstance(one, Var) and not possible:
            t.report('E-TYP-11', node.line, f'was hier steht, hat kein Feld {name}', node)
        elif possible and not known:      # else its type says what the field is
            b = replace(t.use_at[node.path].binding, name=text_of(node), at=(*node.path, name))
            t.own[b], t.wanted[b] = t.var(node.line, left=WAITS), [(use, at) for (_, use, _, at), it in zip(todo, same) if it]
            t.facts.notes.setdefault('of-any-type', []).append(t.own[b])
            own |= {id(use): t.own[b] for use, at in t.wanted[b]}
            meet(b, t)
            waiting(t)
            todo = [e for e, it in zip(todo, same) if not it]
            continue
        todo = todo[1:]


def known_as(got, own):
    """What a use of a value is: the type of all uses of its name, and that of the name from which that one comes."""
    return [resolved(own.get(id(got), got))] + (known_as(got.of, own) if isinstance(got, Var) and got.of is not None else [])


def with_field(name, node, t):
    """The types that have such a field, a new one first."""
    return [typ for typ in reversed(shapes(node.line, node.path, t)) if any(find(typ, name, node, t) is not None for find in FIELD_TYPES)]


def settle(t):
    """The uses of each name meet (TYPE-02), the checks that wait run, literals nothing fixes are Int (NUM-08), and
    what is still open is E-TYP-01 (N1)."""
    for b in t.wanted:
        if b not in t.own:
            t.own[b] = ANY                                # a name of a form the checker does not type
    todo = list(t.own)
    while todo:                                           # a name whose type is known first: it says what its uses are
        b = next((b for b in todo if not open_vars(t.own[b])), todo[0])
        todo.remove(b)
        meet(b, t)
        waiting(t)
    waiting(t)                                            # a program without a name, too
    fields_meet(t)
    for check in t.at_end:
        check()
        waiting(t)
    unknown, near = ([t.own.get(b, ANY) for b in bs] for bs in (t.facts.notes.get('under-unknown', []) + t.unseen, t.facts.notes.get('beside-holes', [])))
    around = beside(unknown + near + t.holes, t)
    under = [] if 'expected' in t.facts.notes else around
    alone = [t.types[node.path] for node in t.unplaced if node.path in t.types]
    open_there = {v for typ in under for v in open_vars(typ)}
    beside_hole = {node.path: whole(own, t) for node, own, cell, written in t.cells if open_there & {*open_vars(own)} and whole(own, t) != ANY}
    for node, own, cell, written in t.cells:             # what does not fit now, no use in a hole makes fit (TYPE-35)
        if open_there & {*open_vars(own)}:
            unify(own, cell, t.trail)                     # first what is computed from the cell, then what is written into it
            waiting(t)
            fits_cell(own, written, node.items[1], t)
            waiting(t)
    unused(t)
    whatever_there(under + alone, t)
    either_number(under + alone, t)
    floats_there(around + alone, t)
    on_both_sides(under + alone, t)
    waits, other = {path: seen(typ, t) for path, typ in t.types.items() if isinstance(seen(typ, t), Var)}, set()
    given_up = lambda: {path for path in waits if seen(t.types[path], t) == ANY}
    findings_now(t, lambda: (leave(unknown + alone, t), other.update(given_up())))
    leave(under + alone, t)
    t.hangs = {path: waits[path] for path in given_up() - other}
    t.give_up(*beside_any(t))
    for fix in FAILING:
        fix(t, [*t.types.values(), *t.own.values()], t.facts.notes.get('waits', []), set())
    one_value(t)
    for first in NUMBERS:
        first(t)
    numbers_are_int([v for node, v in t.literals], t)
    for node, v in t.literals:
        if resolved(v) == INT and not INT_MIN <= integer(node.text) <= INT_MAX:
            t.report('E-TYP-09', node.line, f'das Literal {node.text} ist ein Int außerhalb von -2147483648 bis 2147483647')    # NUM-12, NUM-19
    t.next = t.starts | beside_hole | {node.path: whole(own, t) for node, own, cell, written in t.cells if settled(seen(own, t))}
    for node, own, cell, written in t.cells:
        if open_vars(seen(own, t)):                       # the start value has no whole type, and E-TYP-01 stands where it is open
            if not fits(own, written, t.trail):
                fits_cell(own, written, node.items[1], t)
            still_open(node.items[2].path, own, t)
        t.give_up(cell)
    giving_on = {form.path for form in t.facts.notes.get('forms', []) if form.items[0].text in ('let', 'do')}    # what stands last there is asked itself
    for path, typ in t.types.items():
        if path not in giving_on:
            still_open(path, typ, t)


def beside(types, t):
    """These types, and with them those of each call that still waits for one of them: what fixes the one may fix the others;
    those of the fields of one of them, but a field does not say what it is a field of; and that of a cell which begins with
    one of them (PREV-07)."""
    found, more = [], types
    while more:
        found, there = found + more, {id(v) for typ in found + more for v in open_vars(typ)}
        more = [typ for by, others in waiting_calls(t) if any(id(v) in there for a in by for v in open_vars(a)) for typ in others if any(id(v) not in there for v in open_vars(typ))]
        more += [out for got, out, *_ in t.facts.notes.get('field-of', []) if {id(of) for v in open_vars(got) for of in (v, *copied_from(v))} & there and {*map(id, open_vars(out))} - there]
        more += [cell for node, own, cell, written in t.cells if {*map(id, open_vars(own))} & there and {*map(id, open_vars(cell))} - there]
    return found


def waiting_calls(t):
    """Of each call that waits for a type, those types of which one may fix others, and the others: all of the call with its
    own; but where all follows from the first, no other fixes anything."""
    return ([((*args, out),) * 2 for key in ('waits', 'own-waits') for args, out in t.facts.notes.get(key, [])]
            + [(args[:1], (*args[1:], out)) for args, out in t.facts.notes.get('follows', [])])


def beside_any(t):
    """What is still open in a call of the library of which another type is any by now, but no number: where the call stands,
    a finding or what only the library knows took the type that would fix it (TYPE-20, FIND-04)."""
    calls = [[seen(typ, t) for typ in (*args, out)] for args, out in t.facts.notes.get('waits', [])]
    return [typ for call in calls if ANY in call for typ in call if isinstance(typ, Var) and not typ.number]


def leave(types, t):
    """What the checker does not know there may fix these types (FIND-04, FIND-13), with them what comes of them, and then
    what else is open in a call that waits for one of those."""
    calls = [[{v for typ in part for v in open_vars(typ)} for part in call] for call in waiting_calls(t)]
    while types:
        t.give_up(*types)
        waiting(t)
        found = [call for call in calls if any(resolved(v) == ANY for v in call[0])]
        calls, types = [call for call in calls if call not in found], [v for _, call in found for v in call]


def open_numbers(types):
    return [v for typ in types for v in open_vars(typ) if v.number]


def numbers_are_int(types, t, place=()):
    """Where nothing else fixes what stands for a number, it is an Int (NUM-08), and the checks that waited for it run."""
    for typ in types:
        if isinstance(seen(typ, t), Var) and seen(typ, t).number:
            unify(typ, INT, t.trail)
    waiting(t, place)


def still_open(path, typ, t):
    """E-TYP-01 for what nothing has fixed in the type at this place, unless it lies in a fn that nobody uses (N1)."""
    if not any(lies_in(path, place) for place in t.exempt):
        for v in open_vars(typ):
            if not only_waits(v, t) and ANY not in copied_from(v):     # none of its names has a finding (TYPE-36)
                t.report('E-TYP-01', left_open(v, t), 'nichts legt den Typ fest')


def copied_from(v):
    """The types of the names of which this open type is a use, one name after the other."""
    while v.of is not None:
        v = v.of
        yield resolved(v)


def only_waits(v, t):
    """Is this open type only what comes of another that is not known yet (WAITS)?"""
    return {o.left for o in t.vars if resolved(o) is v} == {WAITS}


def only_unused(t):
    """Does a name belong to a fn that nobody uses, or that only such a one uses: that of the fn itself, and each in it? The
    fn is the value of its name; one in the expression of a name, such as the body of a generate, has its caller there."""
    fns = [(node.path, owner) for node, owner in t.facts.notes.get('fns', []) if gives_a_name(value_place(node.path, t.facts), t.facts)]
    alone = [path for path, owner in fns if path in t.exempt]

    def idle(uses):
        return all(any(lies_in(u.path, place) for place in alone) for u in uses)
    while more := [path for path, owner in fns if owner and path not in alone and idle(u for u in t.facts.uses if u.binding is owner)]:
        alone += more
    owners = [owner for path, owner in fns if path in alone]
    return lambda b: any(b is owner for owner in owners) or any(lies_in(b.place, place) for place in alone)


def gives_a_name(path, facts):
    """Does a let bind what stands at this path to a name or to _?"""
    return any(path == node.path + (1, 2 * i + 1) for node in facts.notes.get('forms', []) if node.items[0].text == 'let'
               for i in range(len((let_parts(node) or ((),))[0])))


def one_value(t):
    """What nothing has shown to be a raster is one value of the CPU, first in the names in use: their uses say what they
    are (TYPE-02). A parameter of a fn that nobody uses stays either: no call says what it is, and nothing more follows from it."""
    in_use = said_in_use(t)
    settled_as_one(in_use, t)
    if t.exempt:                                          # what stays open there takes no number from them (NUM-08)
        numbers_are_int(in_use, t)
    for v in never_said(t):
        bind(v, 'to', ANY, t.trail)
    waiting(t)
    t.give_up(*[v for v in spoiled_vars(t) if shape(v.texel or v) is None])
    settled_as_one(t.types.values(), t)


def said_in_use(t):
    """What the names in use leave open, but for what lies in the type of a name that already has a finding."""
    alone, spoiled = only_unused(t), spoiled_vars(t)
    return [v for b, own in t.own.items() if not alone(b) for v in open_vars(own) if v not in spoiled]


def spoiled_vars(t):
    return [v for own in t.spoiled for v in open_vars(own)]


def never_said(t):
    """What the parameters of a fn that nobody uses leave open, and what else in it has no type for its texel."""
    return [v for b, own in t.own.items() if any(lies_in(b.place, place) for place in t.exempt)
            for v in open_vars(own) if v.texel and (b.place in t.exempt or isinstance(resolved(v.texel), Var))]


def settled_as_one(types, t):
    for v in [v for typ in types for v in open_vars(typ) if v.texel]:
        if resolved(v) is v:
            unify(v, v.texel, t.trail)
            waiting(t)


def either_number(types, t):
    """What the checker does not know there may make an Int or a Float of a number in these types: what is wrong with
    both is wrong whatever it is (FIND-02)."""
    numbers, start, wrong = open_numbers(types), len(t.trail), []
    for number in (INT, FLOAT) if numbers else ():
        for v in numbers:
            unify(v, number, t.trail)
        wrong.append(findings_now(t))
        undo(t.trail, start)
    if numbers:
        t.found.update({at: f for at, (f, _) in wrong[0].items() if at in wrong[1]})


def floats_there(types, t):
    """A number that what stands beside a hole leaves open, and that is too big for an Int, is a Float: only that makes the
    program right (TYPE-39)."""
    big = [v for node, v in t.literals if isinstance(resolved(v), Var) and not INT_MIN <= integer(node.text) <= INT_MAX]
    left = []
    findings_now(t, lambda: (leave(types, t), left.extend(v for v in big if resolved(v) == ANY)))
    for v in left:
        unify(v, FLOAT, t.trail)


def on_both_sides(types, t):
    """What the checker does not know there may say of these values on which side they lie, but not what type their texel
    has, where a use in a GPU body has said it (on_either_side). A type that is the same on both sides, such as that of a
    number beside them or of a field, does not hang on it. What is wrong on both is wrong whatever stands there (FIND-18),
    also where each side reports it at another place: the findings of the one with fewer, as in whatever_there. What only a
    fn that nobody uses takes, and what comes of it, lies on none (one_value)."""
    either, idle = [v for typ in types for v in open_vars(typ) if v.near], {*never_said(t)} - {*said_in_use(t)}
    every = list(dict.fromkeys(v for typ in t.types.values() for v in open_vars(typ)))
    if not either:
        return
    wrong, found = [], []
    for side in (lambda texel: texel, lambda texel: Con('GpuValue', (texel,))):
        def on_it():
            for v in idle:
                bind(v, 'to', ANY, t.trail)
            for v in either:
                if resolved(v) is v:
                    unify(v, side(v.texel), t.trail)
            waiting(t)
            found.append([copied(v, {}) for v in every])
        wrong.append(findings_now(t, on_it))
    t.found.update({at: f for at, (f, _) in min(wrong, key=len).items()})
    for v, here, there in zip(every, *found):
        if here == there and '?' not in show_type(here):
            unify(v, here, t.trail)


def whatever_there(given_up, t):
    """What is wrong with a hole of every shape is wrong whatever stands there (TYPE-35): of the shapes that fit where the
    hole and what depends on it stand, the findings of the one with the fewest. What is found once nothing fixes these
    types any more comes by itself."""
    start = len(t.trail)
    t.give_up(*given_up)
    later = findings_now(t)
    undo(t.trail, start)
    holes = [(path, typ) for path, typ in t.types.items() if of_a_hole(node_at(t.facts, path)) or path in t.ways]
    idle = only_unused(t)                                 # what its fields are no call says, with a hole or without one (N1)
    fields = [(b.at, typ) for b, typ in t.own.items() if '.' in b.name and not idle(b) and {*open_vars(typ)} & {v for g in given_up for v in open_vars(g)}]
    for v, path in [(v, path) for path, typ in holes + fields for v in open_vars(typ)]:
        found = []
        around = {('E-TYP', p[:-1]) for p, typ in t.types.items() if v in open_vars(typ)}
        for shape in t.ways.get(path) or shapes(v.line, path, t):
            if unify(v, shape, t.trail):
                found.append({at: f for at, f in findings_now(t).items() if at not in later and (shape != NEW or at[0] not in BROUGHT)})
            undo(t.trail, start)
        if all(found):
            fitting = [f for f in found if not around & {(code[:5], place) for (code, _), (_, place) in f.items()}] or found
            t.found.update({at: f for at, (f, _) in min(fitting, key=len).items()})


NEW = Con('Neuer Typ')    # a type that the program does not name yet: it may have any field
BROUGHT = ('E-ZEICHNEN-01', 'E-ANIMATION-01')     # what its definition can heal: the field pos, the field t
OWN_TYPES = []            # functions(typing) -> the names of the types the program defines (chapter 56)
NEVER_WRITTEN = []            # types of the library no program writes as such (chapter 67)


def shapes(line, path, t):
    """One type of each kind, what stands in it open, of a function one like each there is; in a defop also those its type
    variables stand for."""
    counts = {len(f.args) - 1 for f in map(resolved, t.types.values()) if is_function(f)}
    named = [name for names in OWN_TYPES for name in names(t)] + [name for place, sig in t.signatures.items() if lies_in(path, place) for name in sig.rigid]
    return ([Con(head, (t.var(line),)) for head in [*WITH_ONE_TYPE, 'Pool'] if head not in LEFT_OUT] + [Con(head, (t.var(line), t.var(line))) for head in WITH_TWO_TYPES]
            + [fn_type([t.var(line)] * n, t.var(line)) for n in counts] + [Con(name) for name in [*KNOWN, *named]] + [*(typ for typ in LIBRARY_TYPES.values() if typ != ANY), *NEVER_WRITTEN, NEW])


def findings_now(t, look=lambda: None):
    """What the checks that wait find with the types as they are now; nothing of it stays. `look` sees the types they leave."""
    start, later, found, sides, stops, places, lifts = len(t.trail), t.later, t.found, t.sides, len(t.facts.undetermined), t.places, len(t.lifts)
    notes, t.facts.notes = t.facts.notes, notes_copy(t.facts.notes)
    t.later, t.found, t.sides, t.places = list(later), {}, list(sides), {}
    waiting(t)
    look()
    wrong, t.later, t.found, t.sides = {at: (f, t.places.get(at, NOWHERE)) for at, f in t.found.items()}, later, found, sides
    t.places, t.facts.notes = places, notes
    undo(t.trail, start)
    del t.facts.undetermined[stops:], t.lifts[lifts:]
    return wrong


def left_open(v, t):
    """The line of what leaves the type open (TYPE-29): the first empty value of this type, else the first call, else
    the first parameter."""
    found = [(LEFT_OPEN.index(o.left), o.line) for o in t.vars if resolved(o) is v and o.left != WAITS]
    return min(found)[1] if found else v.line


def waiting(t, place=()):
    """Run the checks that wait for a type at this place until none of them gets further."""
    while True:
        done = []
        for ready, check, t.here in t.later:
            if lies_in(t.here, place) and ready():
                check()
                done.append((ready, check, t.here))
        if not done:
            return
        t.later = [waits for waits in t.later if waits not in done]


def meet(b, t):
    """The uses of one name meet its own type (TYPE-02), in the order of the text. A use that fits the name's own type
    alone but not together with an earlier one is E-TYP-10 and names both lines (TYPE-03, TYPE-22, FN-10); one that does
    not fit because the type of the name has become another is a finding of the place that fixed it (against). A use that
    makes something wrong at its own place or in the name's own expression fixes nothing after that finding (TYPE-20); one
    that makes something wrong elsewhere, such as at a later use, holds (TYPE-22). A use at a hole or at what only the
    library knows fixes nothing (TYPE-06); it only leaves open what no other use fixes."""
    own, held, dropped, spoiled, start = t.own[b], [], [], [], len(t.trail)
    uses = sorted(t.wanted.get(b, []), key=lambda use: use[1].path)
    before = findings_now(t)     # what is wrong without this name is no fault of a use
    hint = ', Vorschlag: defop' if b in t.fns else ''
    value = b.place if b.index is None else (*b.place, 1, 2 * b.index + 1)      # where its own expression stands
    for want, node in uses:
        t.here = node.path
        if open_vars(own) and any(inside(node, t.facts) for inside in IN_GPU_BODY):
            want = on_either_side(want, node, t)
        mark, met, joins = len(t.trail), t.trail.met, unify(own, want, t.trail, holes=False)
        now = findings_now(t) if joins and len(uses) > 1 else before
        more = [at for at in now if at not in before]
        if not any(lies_in(node.path, now[at][1]) or lies_in(now[at][1], value) for at in more):
            before = now
        else:
            more = [at for at in more if lies_in(node.path, now[at][1])] or more     # where the use stands, not also where the name does
            t.found = {at: now[at][0] for at in more} | t.found
            t.places = {at: now[at][1] for at in more} | t.places
            undo(t.trail, mark)
            dropped.append(want)
            t.give_up(want)
            spoiled = [own]                               # what the other uses leave open in it, this one might have fixed
            continue
        if joins:
            held.append((own, want))
        if joins and t.trail.met is met:
            continue
        code, place = (fixed_by(want) or ('E-TYP-09', node))[:2]
        undo(t.trail, start)                              # without the earlier uses: does it fit, and is it one type?
        met, alone = t.trail.met, unify(own, want, t.trail)
        meets = t.trail.met is not met
        undo(t.trail, start)
        for earlier in held:
            unify(*earlier, t.trail, holes=False)
        twice = f"'{b.name}' wird in Zeile {uses[0][1].line} und in Zeile {node.line} mit zwei Typen gebraucht{hint}"
        if joins and meets:
            t.sides.append((place, f'{text_of(place)}: {show_type(want)} und {show_type(own)}', code))
        elif joins:
            t.sides.append((node, twice, 'E-TYP-10'))
        elif alone:
            t.against(own, want, node) if '.' in b.name else t.report('E-TYP-10', node.line, twice)       # a field is no name (fields_meet)
            dropped.append(want)
            t.spoiled.append(own)                         # and what is left open at the end
        else:
            more = t.against(own, want, node)
            held, dropped = held + more[0], dropped + more[1]
        t.give_up(*dropped)
    for pair in held:
        unify(*pair, t.trail)
    t.give_up(*[v for typ in spoiled for v in open_vars(typ) if v.texel is None])     # a raster or one value: which of them, a use may still say (one_value)
    t.spoiled += spoiled


IN_GPU_BODY = []          # functions(node, facts) -> does the node stand in a GPU body, as the text writes it? (chapter 66)


def hangs_on_a_hole(typ, t):
    """May what stands in a hole still fix this type?"""
    there = {id(v) for hole in beside(t.holes, t) for v in open_vars(hole)}
    return any(id(v) in there for v in open_vars(typ))


def on_either_side(want, node, t):
    """The type a use in a GPU body wants of a name: there a T is a (GpuValue T) too, and what another use on the top
    level or a call may still fix is which of the two it is. Where the type of the use is open, it is not known yet
    whether it is a texture or a volume, which the name then takes as it is, before anything else waits for that type."""
    whole = resolved(want)
    if whole == ANY or shape(whole) in ('Texture', 'Volume') or isinstance(whole, Var) and one_alone(whole):
        return want
    if isinstance(whole, Var):
        either = one_or_raster(node.line, texel_view(whole, t), near=False)

        def known():
            return resolved(either) == ANY or any(shape(typ) in ('Texture', 'Volume') for typ in (whole, either))

        def at_the_end():                                 # no other use says it
            if hangs_on_a_hole(whole, t):                 # what stands there does, and then it is one value (one_value)
                t.later = [(lambda: not all(isinstance(resolved(typ), Var) for typ in (whole, either)),
                            lambda: t.expect(either, whole if isinstance(resolved(whole), Var) or not only_unused(t)(t.use_at[node.path].binding) else on_either_side(whole, node, t), node, text_of(node)), node.path), *t.later]
            elif open_vars(whole):
                t.expect(either, whole, node, text_of(node))
        t.later = [(known, lambda: t.expect(either, whole, node, text_of(node)), node.path), *t.later]
        t.at_end.append(at_the_end)
        return either
    if whole.args and shape(whole) == '':
        return Con(whole.name, tuple(on_either_side(a, node, t) for a in whole.args))
    return one_or_raster(node.line, whole.args[0] if whole.args else want)


def unused(t):
    """A fn that nobody uses leaves its parameters open, and that is no error (N1)."""
    used = set(t.wanted)                                  # a use before its binding or on a circle does not count (of_name)
    blank = [node.path + (1, 2 * i + 1) for node in t.facts.notes.get('forms', []) if node.items[0].text == 'let'
             for i, name in enumerate((let_parts(node) or ((),))[0]) if is_blank(name)]    # nobody can use what stands at _
    t.exempt += [node.path for node, owner in t.facts.notes.get('fns', [])
                 if (owner not in used if owner is not None else any(lies_in(node.path, place) for place in blank))]
```

Den Vorschlag `defop` nennt der Befund, wo der Name an einen `fn` gebunden ist ([[FN-10]]):

```pycon
>>> facts = gather(read('(let [f (fn [x] x)]\n  (if (f true) (f 1) 2))'))
>>> [f.text for f in typing(facts).found.values()]
["'f' wird in Zeile 2 und in Zeile 2 mit zwei Typen gebraucht, Vorschlag: defop"]
```

Jeder weitere Gebrauch trifft auf den Typ der früheren, die passten; was der Gebrauch brachte, der nicht passte, gilt nicht. Ebenso gilt nicht, was ein Gebrauch brächte, mit dem etwas, das auf einen Typ wartet, an seiner Stelle oder im Ausdruck des Namens falsch wird; dessen Befund bleibt (`findings_now`, [[TYPE-20]]). Wird es an einer anderen Stelle falsch, gilt der Gebrauch ([[TYPE-22]]). Hier hat `f` den Typ, den `(f 1)` ihm gibt, und `(f true)` wie `(f false)` bekommen einen Befund:

```fuga finding=E-TYP-10@3,E-TYP-10@4
(let [f (fn [x] x)
      a (+ (f 1) 1)
      b (if (f true) 1 2)
      c (if (f false) 1 2)]
  (+ a (+ b c)))
```

Was auf einen Typ wartet, prüft der Prüfer, sobald die Gebräuche sich getroffen haben, und bevor ein offenes Zahlliteral ein `Int` wird. Den Typ von `q` kennt er erst, wenn `(f (P :x 0.5))` auf `f` trifft; `q.x` ist ein `Float`, und so ist die `1` in `(+ q.x 1)` 1.0:

```fuga clean value=1.5
(defrecord P (x Float))
(let [f (fn [q] (+ q.x 1))]
  (f (P :x 0.5)))
```

Ebenso, wenn erst eine andere wartende Prüfung den Typ bekannt macht: Den Typ von `q` kennt er, wenn er `p.q` geprüft hat:

```fuga clean value=1.5
(defrecord Q (x Float))
(defrecord P (q Q))
(let [f (fn [q] (+ q.x 1))
      g (fn [p] (f p.q))]
  (g (P :q (Q :x 0.5))))
```

Was erst ein `Int` geworden ist, prüft er danach: Ein `Int` hat kein Feld `x` ([[REC-04]]):

```fuga finding=E-TYP-11@2
(let [n 1]
  n.x)
```

Ein Parameter, dessen Gebrauch in einem GPU-Körper steht, kann ein Raster sein oder ein Wert, bis ein Gebrauch es sagt (`one_or_raster`). Sagt es keiner, ist er ein Wert, zuerst in den Namen, die jemand benutzt (`one_value`). Ein `fn`, den niemand benutzt, nimmt einem anderen darum nichts: `w` reicht nur weiter, was `z` nimmt, und das ist nach `(z e)` ein `Vec2` ([[TYPE-02]]). Der hat kein Feld `xy`:

```fuga finding=E-TYP-11@1
(let [z (fn [q] q.xy)
      w (fn [q] (z q))]
  (for-each [e (append (pool Vec2 :capacity 1 :domain :gpu) [(vec2 1.0 2.0)])] (z e)))
```

Neben seinem Feld `x` ist die `2` 2.0:

```fuga clean value=gpu<2.0>
(let [z (fn [q] (max q.x 2))
      w (fn [q] (z q))]
  (for-each [e (append (pool Vec2 :capacity 1 :domain :gpu) [(vec2 1.0 2.0)])] (z e)))
```

Und `sample` nimmt ihn nicht, gleich auf welcher Seite der Pool liegt:

```fuga finding=E-TYP-09@3
(let [z (fn [q] (sample q (vec2 0.5 0.5)))
      w (fn [q] (z q))]
  (for-each [e (append (pool Vec2 :capacity 1) [(vec2 1.0 2.0)])] (z e)))
```

Unbenutzt ist nur ein `fn`, der selbst der Wert seines Namens ist. Der Körper eines `generate` hat seinen Aufrufer auch dort, wo niemand das Bild benutzt: Was er mit `z` tut, ist ein Gebrauch, auch neben einem unbenutzten `fn`:

```fuga finding=E-TYP-11@1 size=2x1
(let [z (fn [q] q.xy)
      a (generate (rel 1.0) (fn [p] (z p.uv)))
      w (fn [q] (z q))]
  1)
```

```fuga finding=E-TYP-11@1 size=2x1
(let [z (fn [q] q.xy)
      _ (let [w (fn [q] (z q))] (generate (rel 1.0) (fn [p] (z p.uv))))]
  1)
```

Dasselbe gilt für einen `fn` in diesem Körper, den der Körper ruft:

```fuga finding=E-TYP-11@1 size=2x1
(let [a (generate (rel 1.0) (fn [p] (let [k (fn [q] q.xy)] (k p.uv))))]
  1)
```

Nur die Parameter eines unbenutzten `fn` bleiben offen. Ruft er `z` mit einem Wert, dessen Typ feststeht, sagt auch das, was `z` nimmt:

```fuga finding=E-TYP-11@1 size=2x1
(let [z (fn [q] q.xy)
      w (fn [u] (generate (rel 1.0) (fn [p] (z p.uv))))]
  1)
```

Benutzen einen `fn` nur solche, kann auch sein Parameter noch ein Raster sein oder ein Wert, wenn er von ihren kommt:

```fuga clean value=1
(let [y (fn [q] (+ q 1.0))
      z (fn [q] (y q))
      w (fn [q] (let [k (fn [r] (+ (z r) q))] (k q)))]
  1)
```

Offen bleibt auch, was in ihm sonst nichts festlegt, wie ein Element seines Parameters oder einer leeren Liste:

```fuga clean value=1
(let [z (fn [q] (max q q))
      w (fn [q] (for-each [e q] (z e)))]
  1)
```

```fuga clean value=1
(let [z (fn [q] (max q q))
      w (fn [q] (for-each [e []] (z e)))]
  1)
```

Trifft sein Ergebnis auf den Typ einer Zahl, ist es kein Raster, und dem Namen der Zahl nimmt er nichts:

```fuga finding=E-TYP-11@3
(let [n 1
      w (fn [q] [n (max q q)])]
  n.x)
```

```fuga finding=E-TYP-12@1
(let [z (fn [q] (mix q q 0.5))
      w (fn [q] (z (max q q)))]
  (z 1))
```

Ebenso ein Texel aus einem Raster, das sein Parameter wäre:

```fuga finding=E-TYP-11@1 size=2x1
(let [z (fn [q] q.x)
      w (fn [q] (generate (rel 1.0) (fn [p] (z (texel q p.px)))))]
  (z 1))
```

Die Zahl bleibt ein `Int`, wie ohne `w` ([[NUM-08]]), und ist für einen zu groß ([[NUM-12]]):

```fuga finding=E-TYP-09@3 size=2x1
(let [z (fn [q] (+ q 1))
      w (fn [r] (generate (rel 1.0) (fn [p] (+ r (z (texel r p.px))))))]
  (z 3000000000))
```

Was ein falscher Gebrauch offen lässt, legt auch dann nichts mehr fest, und kein `E-TYP-01` kommt dazu ([[TYPE-20]]):

```fuga finding=E-TYP-09@3
(let [z (fn [p] (length p))
      u (fn [q] (+ (z q) (length q)))]
  (z 1.0))
```

Ebenso, wo zwei Gebräuche nicht zusammenpassen und der erste im unbenutzten `fn` steht:

```fuga finding=E-TYP-10@3
(let [z (fn [q] (max q q))
      w (fn [q] (z (z q)))]
  (not (z 1.0)))
```

```fuga finding=E-TYP-10@3 size=2x1
(let [z (fn [q] (sample q (vec2 0.5 0.5)))
      w (fn [q] (z (sin q)))]
  (z (fill (rel 1.0) (vec2 0.5 0.25))))
```

Das gilt auch für den Parameter des unbenutzten `fn`, der dadurch offen bleibt:

```fuga finding=E-TYP-11@1,E-TYP-10@4
(let [z (fn [q] q.x)
      y (fn [q] (z q))
      w (fn [q] (y [q]))]
  (y 1))
```

Was davor feststeht, bleibt falsch. Ein `Float` hat kein Feld `x`, was auch immer der zweite Gebrauch bringt:

```fuga finding=E-TYP-11@1,E-TYP-10@4 size=2x1
(let [z (fn [q] q.x)
      a (generate (rel 1.0) (fn [p] (z p.uv.x)))
      b (generate (rel 1.0) (fn [p]
          (z p.uv)))]
  1)
```

```fuga finding=E-TYP-09@2
(let [z (fn [q] (sample q (vec2 0.5 0.5)))
      y (fn [q] (z (z q)))]
  (for-each [e (append (pool Vec2 :capacity 1 :domain :gpu) [(vec2 1.0 2.0)])] (y e)))
```

Die Formen aus [[30-names]] bis [[50-fn]]: `let` und `do` haben den Typ ihres Körpers, `if` den seiner Zweige ([[TYPE-04]]), deren Bedingung ein `Bool` ist ([[IF-04]]), ein `cond` den seiner Fälle, alle zugleich ([[COND-06]]); `prev` den seiner Zelle, die ihr Startwert allein festlegt ([[PREV-07]], [[PREV-08]]); ein `fn` ist eine Funktion; ein `for-each` gibt seinen Namen die Elemente seiner Sammlungen. Steht der Typ seines Körpers erst später fest, wartet die Prüfung seines Ergebnisses darauf, höchstens bis die Gebräuche aller Namen sich getroffen haben: Was dann kein `Unit` ist, ist ein Element. Gibt der Körper nur ein Element einer leeren Liste weiter, wartet sie nicht. Ihr Befund steht an der Stelle, die festgelegt hat, was das Ergebnis sein müsste, wie er dort stünde, wäre der Typ gleich bekannt (`against`).

Auch die Teile einer Form, die falsch geschrieben ist, bekommen ihre Typen, wenn sie keine Namen bindet ([[FIND-09]], [[FIND-10]]):

```fuga finding=E-FORM-02@1,E-TYP-09@1
(if (+ 1 true)
  1)
```

```fuga finding=E-AUFRUF-01@1,E-TYP-09@1
(entered? (+ 1 true))
```

Die Bedingung von `reset-when` und `every-when` ist ein `Bool` ([[RESET-07]], [[EVERY-26]]); der Befund steht an ihr, nur ein Raster als Bedingung ist `E-LIFT-01` am Kopf der Form ([[RASTER-41]]):

```fuga finding=E-TYP-09@1
(reset-when 1
  2)
```

`(every n k)` hat den Typ seines Körpers wie das `every-when`, für das es steht ([[44-every-when]]); `pulse-every` ist ein `Bool` und nimmt `n` und sonst nur `:phase` ([[EVERY-14]]). Körper und `n` liest der Prüfer wie jeden anderen Ausdruck:

```fuga finding=E-TYP-09@1
(every 2 (+ 1 true))
```

Auch `n`, wo der Prüfer dazu `E-FORM-03` meldet ([[EVERY-21]]); die Sitzung fragt nur die Prüfung der Typen:

```pycon
>>> list(typing(gather(read('(every (+ 1 true) 1)'))).found)
[('E-TYP-09', 1)]
>>> list(typing(gather(read('(pulse-every (+ 1 true))'))).found)
[('E-TYP-09', 1)]
```

Nach einem Befund an einer Funktion legt nichts mehr fest, was in ihr offen ist, wie nach jedem Befund: Kein `E-TYP-01` kommt für den Parameter des `fn` dazu, weder am `if` noch in der Zelle. Im ersten Beispiel ist der Wert von `main` die Funktion, und das ist dazu `E-FUNKTION-02` in Zeile 1 ([[FN-32]]):

```fuga finding=E-FUNKTION-01@2,E-FUNKTION-02@1
(let [f (fn [x] x)]
  (if true f f))
```

```fuga finding=E-FUNKTION-02@1
(let [c (prev c (fn [y] y))]
  1)
```

Auch kein Gebrauch der Zelle bekommt danach einen, hier mit zwei Typen für `y`:

```fuga finding=E-FUNKTION-02@1
(let [c (prev c (fn [y] y))
      a (c 1)
      b (c true)]
  1)
```

Die Gebräuche eines Namens, den der Startwert bindet, treffen sich dort einmal; der Befund an ihnen steht dann, und kein zweiter folgt ihm:

```fuga finding=E-FUNKTION-02@1,E-TYP-10@1
(let [c (prev c (fn [y] (bounded y y)))]
  1)
```

```fuga finding=E-TYP-10@4
(let [x (prev x
          (let [f (fn [z] z)]
            (+ (f 1)
               (if (f true) 1 2))))]
  x)
```

Hat der Startwert keinen ganzen Typ, steht der Befund an dem, was ihn offen lässt, hier an der leeren Liste ([[TYPE-29]]), und kein zweiter am `prev`:

```fuga finding=E-TYP-01@2
(let [c (prev c
           [])]
  (count c))
```

Dass die Zelle eine Liste hält, steht trotzdem fest, und mit ihr zu rechnen ist ein eigener Fehler:

```fuga finding=E-TYP-01@1,E-TYP-06@2
(let [c (prev c [])
      n (+ c 1)]
  1)
```

```fuga finding=E-TYP-01@1
(let [xs []
      c (prev c xs)]
  (count (append c [1])))
```

Auch eine Rechnung mit der Zelle bekommt dann keinen Befund, hier in Zeile 3:

```fuga finding=E-TYP-01@1
(let [xs []
      c (prev c xs)
      n (+ c 1)]
  1)
```

Was in die Zelle kommt, passt vielleicht zu keinem Typ, den der Startwert noch bekommen kann; dann ist es `E-TYP-05` ([[PREV-12]]), auch in einem `fn`, den niemand ruft ([[FN-09]]). Hier ist der Startwert eine Liste, was `y` auch ist; der `prev` im `fn` ist dazu `E-REIN-01` ([[FN-02]]):

```fuga finding=E-TYP-05@2,E-REIN-01@2,W-ZUSTAND-03@2
(let [g (fn [y]
          (let [n (prev true [y])] 1))]
  1)
```

Der Befund steht an dem, was in die Zelle käme:

```fuga finding=W-ZUSTAND-03@2,E-TYP-05@3
(let [xs []
      n (prev
          true
          xs)]
  1)
```

Legt nichts den Typ des Startwerts fest, legt auch die Zelle ihn nicht fest, in die derselbe Name geschrieben wird:

```fuga finding=E-TYP-01@1
(let [k []
      n (prev k k)]
  1)
```

```fuga finding=E-TYP-01@1
(let [k []
      n (prev n k)
      j (if true n k)]
  1)
```

Die Zelle bekommt ihren Typ in Runden: Nennt der Startwert etwas von außerhalb, dessen Typ noch offen ist, kennt der Prüfer ihn erst, wenn alle Gebräuche sich getroffen haben. Dann bestimmt er die Typen des Programms noch einmal, mit diesem Typ für die Zelle, bis sich keiner mehr ändert; was die letzte Runde meldet, gilt. So steht jeder Befund, wo er bei einem Literal als Startwert stünde. Hier kennt erst die zweite Runde den Typ von `m`, damit macht `(+ k (float m))` `k` zum `Float`, und erst die dritte weiß es an `n`:

```fuga clean value=2.0
(let [l 2
      m (prev m l)
      k 1
      j (+ k (float m))
      n (prev n k)]
  (+ n 1))
```

Ein Zahlliteral ohne Punkt ist als Startwert gleich ein `Int` ([[PREV-08]]) und braucht keine zweite Runde:

```pycon
>>> typing(gather(read('(let [n (+ (prev n 0) 1)] n)'))).starts, typing(gather(read('(let [k 0 n (+ (prev n k) 1)] n)'))).starts
({}, {(0, 1, 3, 1): Con(name='Int', args=())})
```

Findet eine Runde einen Fehler, bleibt an seinen Stellen offen, was er nicht festlegt (`give_up`); eine Zelle bekommt daraus keinen Typ, und einen, den sie schon hat, behält sie. So bleibt der Befund bis zur letzten Runde. Hier braucht die Bedingung `n` als `Bool`, der Zweig daneben als das, was `k` ist, und das sind zwei Typen ([[TYPE-03]]); unten ist `k` eine Liste, und die Zelle hielte eine `Option`:

```fuga finding=E-TYP-10@3
(let [k 1
      n (prev n k)
      a (if n n k)]
  k)
```

```fuga finding=E-TYP-05@2
(let [k [1 2]
      v (prev k (first k))]
  2.5)
```

Was eine frühere Runde über das Programm festgehalten hat, zählt nicht. Hier gibt das erste `send` dem Ausgang `p` den Typ der Zelle, `Int`, und `1.5` in Zeile 4 passt nicht dazu ([[PORT-35]]); bliebe der Typ aus der ersten Runde, die den der Zelle noch nicht kennt, stünde der Befund in Zeile 3:

```fuga finding=E-TYP-09@4
(let [k 3
      n (+ (prev n k) 1)]
  (send n -> p)
  (send 1.5 -> p))
```

Auch woran sie anhielt, zählt nicht:

```pycon
>>> facts = gather(read('(let [k (pool Int :capacity 1) n (prev n k)] (= n n))'))
>>> typing(facts).found, facts.undetermined
({}, ['library: = an (Pool Int) in Zeile 1'])
```

Ebenso nach einem Schlüssel, der keiner ist ([[EACH-22]]):

```fuga finding=E-TYP-02@1
(for-each [x [1] :key []]
  (prev x 0))
```

Ein `for-each` über Ereignisse gibt Ereignisse ([[EACH-03]]):

```fuga clean value=1
(defop f [(es (Events Int))] -> (Events Int) (for-each [e es] (+ e 1)))
1
```

```python
@typer('let')
def type_let(node, t):
    names, exprs, body = let_parts(node)
    for i, e in enumerate(exprs):
        b = t.binding(node.path, i)
        got = type_of(e, t)
        if b is not None:                                 # _ binds nothing (LET-09)
            shown = binder_type(names[i], t, WAITS)
            if isinstance(shown, Con):                    # its writing says what it is (BINDERS)
                t.expect(shown, got, e, text_of(names[i]))
                got = shown
            t.own[b] = got
            if is_call(e) and e.items[0].text == 'fn':
                t.fns.add(b)
    return body_type(body, t)


@typer('do')
def type_do(node, t):
    if len(node.items) < 2:
        t.miscalled(node, 'do ohne Ausdruck')
    return no_function(body_type(node.items[1:], t), node, t)


@typer('if')
def type_if(node, t):
    """IF-04: the condition is a Bool; TYPE-04: the branches get their type together, the one the if has."""
    condition, then, otherwise = node.items[1:]
    if goes_on(otherwise):
        return type_cond(node, t)
    condition_type(type_of(condition, t), condition, 'die Bedingung des if', t)
    return no_function(t.together([(type_of(e, t), e) for e in (then, otherwise)], 'die Zweige des if'), node, t)


def type_cond(node, t):
    """COND-06: the cases of a cond get their type together, like the branches of a match."""
    result, fit = t.var(node.line), True
    for step in stairs_of(node):
        condition_type(type_of(step.items[1], t), step.items[1], 'die Bedingung eines Falls', t)
    for value in values_of(node):
        fit = t.expect(result, type_of(value, t), value, 'die Fälle des cond') and fit
    return no_function(result, node, t) if fit else ANY   # where the cases do not fit, only that (TYPE-25)


def condition_type(got, node, what, t):
    """A condition is a Bool; that it is no texture and no volume, and where it may be a value on the GPU, GPU-30 says."""
    if shape(got) not in ('Texture', 'Volume'):
        t.expect(BOOL, texel_view(got, t), node, what)


def no_function(got, node, t, code='E-FUNKTION-01', element=None, among=()):
    """What if, match and the other forms that choose a value give is no function (E-FUNKTION-01); a function is no
    element, no value in a cell and no payload (E-FUNKTION-02): the check waits until the type is known. The collection
    around an element with this finding has elements of any type, so that nothing outside it finds the function again. An
    element that is a function only because another one of them (among) is has none: that one has it (TYPE-20)."""
    def ready():
        whole = seen(got, t)
        return not isinstance(whole, Var) and (code == 'E-FUNKTION-01' or has_function(whole) or not open_vars(whole))

    def check():
        whole = seen(got, t)
        by = fixed_by(got)
        if by and by[1] in among:
            return
        if code == 'E-FUNKTION-01' and whole.name == 'Fn' or code != 'E-FUNKTION-01' and has_function(whole):
            t.report(code, (node if code == 'E-FUNKTION-01' else t.origin(node)).line, f'{text_of(node)} gibt eine Funktion')
            t.give_up(whole)
            if element:
                bind(element, 'to', ANY, t.trail)
    t.soon(check, ready)
    return got


def has_function(typ):
    typ = resolved(typ)
    return isinstance(typ, Con) and (typ.name == 'Fn' or any(has_function(a) for a in typ.args))


@typer('prev')
def type_prev(node, t):
    """The start value alone gives the cell its type (PREV-07, PREV-08); what the prev writes into it is expected to
    have that type (N5), and its finding is E-TYP-05. Where the start value names something from outside whose type is
    still open, the cell has the type an earlier round found, or none yet (typing)."""
    target, start = node.items[1:]
    before = len(t.facts.notes.get('waits', []))
    own = type_of(start, t)
    meet_in(start.path, t)
    if not (any(u.binding is not None and lies_in(u.path, start.path) and not lies_in(u.binding.place, start.path) for u in t.facts.uses)
            or any(lies_in(p, start.path) for p in t.facts.notes.get('typed-like-names', []))):
        fixed_alone(own, start.path, f'der Startwert {text_of(start)}', t, before)
    hole = any(v in left_to_holes(start.path, t) for v in open_vars(own))         # an expression there says more of the start value (TYPE-35)
    t.here = node.path                                    # the checks that ran meanwhile have places of their own (waiting)
    cell = seen(own, t) if hole or closed(own, t) else from_before(t.starts.get(node.path) or t.var(node.line), node.line, t)
    if has_function(cell):
        t.report('E-FUNKTION-02', t.origin(start).line, f'{text_of(start)} gibt eine Funktion')
        t.give_up(seen(own, t), cell)
    if hole:
        no_function(cell, start, t, 'E-FUNKTION-02')      # what the prev writes or a use of the cell may say that it is one
    written = type_of(target, t)
    if not (hole or closed(own, t)):
        t.cells.append((node, own, cell, written))
    if isinstance(cell, Var) and not (hole or cell.number):
        return cell                                       # a type no round has found yet expects nothing (settle)
    if any(reads(t) for reads in READS_EVENTS):
        t.at_end.append(lambda: fits_cell(cell, written, target, t))
    else:
        fits_cell(cell, written, target, t)
    return cell


def meet_in(place, t):
    """The names bound in the expression at this place meet their uses there, once: settle finds none left."""
    for b in list(t.own):
        if lies_in(b.place, place) and b in t.wanted:
            meet(b, t)
            t.met += t.wanted[b]
            t.wanted[b] = []
    waiting(t, place)


def left_to_holes(place, t):
    """The open types that an expression in a hole may still fix (TYPE-35): that of the hole and those beside it, and where
    one of them stands in the expression at this place, also what comes there of a type that is not known yet, and what
    is beside that."""
    free = {v for typ in beside(t.holes, t) for v in open_vars(typ)}
    there = {v for path, typ in t.types.items() if lies_in(path, place) for v in open_vars(typ)}
    comes = [v for v in there if free & there and only_waits(v, t)]
    return {v for typ in beside([*free, *comes], t) for v in open_vars(typ)}


def fixed_alone(typ, place, what, t, before):
    """What stands at this place alone gives this type, of the cell of a prev or of a Control (SRC-25): nothing outside
    fixes what is open in it, and a number without a point is an Int, as settle says it too (PREV-08). `before` says how
    many calls waited before the checker came to this place."""
    free = left_to_holes(place, t)
    for fix in FAILING:
        fix(t, [typ], t.facts.notes.get('waits', [])[before:], free)
    numbers_are_int([v for n, v in t.literals if lies_in(n.path, place) and resolved(v) not in free], t, place)
    t.give_up(*[v for v in spoiled_vars(t) if v not in free])            # a use that was wrong might have fixed it
    waiting(t, place)
    for v in open_vars(typ):
        if not (has_function(typ) or v.texel or v in free):            # whether it is a raster, settle says
            t.report('E-TYP-01', left_open(v, t), f'{what} hat keinen ganzen Typ')
            unify(v, ANY, t.trail)


READS_EVENTS = []         # functions(typing) -> does the program read events: then a prev may stand over some (chapter 61)


def fits_cell(cell, written, target, t):
    """What a prev writes has the type of its cell (N5); of events PREV-13 says what holds, and their type nothing
    more."""
    whole = seen(written, t)
    if not (isinstance(whole, Con) and whole.name == 'Events'):
        t.expect(cell, written, target, 'was prev in die Zelle schreibt', 'E-TYP-05')


def each_alone(items, t):
    """Expressions whose place expects nothing: the parts of a form that is not written as it must be (apart in
    20-expressions), which is like a hole (FIND-12), and the arguments of a call that has no place for them."""
    for item in items:
        type_of(item, t)
    t.unplaced += items
    return ANY


@typer('reset-when', 'every-when')
def type_when(node, t):
    """The condition is a Bool (RESET-07, EVERY-26); the form has the type of its body."""
    condition_type(type_of(node.items[1], t), node.items[1], f'die Bedingung von {node.items[0].text}', t)
    return no_function(body_type(node.items[2:], t), node, t)


@typer('every')
def type_every(node, t):
    """Like the every-when it stands for (44-every-when): the type of its body; the beat is that of the library."""
    whole = rewritten_every(node)
    TYPERS['pulse-every'](whole.items[1], t)
    return no_function(body_type(whole.items[2:], t), node, t)


@typer('pulse-every')
def type_pulse_every(node, t):
    """A Bool; it takes n, or n with :phase (EVERY-14, EVERY-23); anything else is E-AUFRUF-01."""
    for item in node.items[1:]:
        type_of(item, t)
    if len(node.items) != 2 and not phased(node):
        t.miscalled(node, 'pulse-every nimmt n und sonst nur :phase')
    return BOOL


@typer('entered?')
def type_entered(node, t):
    """(entered?) takes nothing and is a Bool (ENTER-01)."""
    for item in node.items[1:]:
        type_of(item, t)
    if len(node.items) > 1:
        t.miscalled(node, 'entered? nimmt kein Argument')
    return BOOL


@typer('fn')
def type_fn(node, t):
    params, body = fn_parts(node)
    types = []
    for i, p in enumerate(params):
        v = binder_type(p, t, 'parameter')
        b = t.binding(node.path, i)
        if b is not None:
            t.own[b] = v
        types.append(v)
    return fn_type(types, body_type(body, t))


BINDERS = []              # functions(name, typing, left) -> the type a name begins with where its writing says something of it, None otherwise (chapter 85: a pair)


def binder_type(name, t, left):
    """The type a name begins with where a fn or a for-each binds it: nothing is known of it, unless its writing says so
    (BINDERS); left says what it is where nothing fixes it."""
    return next((typ for typ in (f(name, t, left) for f in BINDERS) if typ is not None), None) or t.var(name.line, left=left)


def collection_kind_of(typ, t):
    """Which collection this type is: List, Pool or Events; ? for a hole, '' for what is none, None as long as nothing says it."""
    whole = seen(typ, t)
    if isinstance(whole, Var):                            # a raster is none either, whatever its texels are
        return '' if whole.number or whole.texel and collection_kind_of(whole.texel, t) == '' else None
    return whole.name if whole.name in ('List', 'Pool', 'Events', ANY.name) else ''


def element_of(collection, node, t, out):
    """The element type of a collection, once its type is known: of a list, a pool or events; an element where a
    collection is expected is E-TYP-07 (N23)."""
    def check():
        whole, kind = seen(collection, t), collection_kind_of(collection, t)
        if kind and kind != ANY.name:
            t.becomes(whole.args[0], out, node)
            return
        if not kind:
            t.report('E-TYP-07', t.origin(node).line, f'{text_of(node)} ist keine Sammlung' + by_entries('E-TYP-07', whole))
        t.give_up(out, *getattr(whole, 'args', ()))
    t.facts.notes.setdefault('of-any-type', []).append(out)
    t.soon(check, lambda: collection_kind_of(collection, t) is not None)
    return out


KEYS = []                 # functions(type, typing) -> True where the type is a key, False where not, None where they do not know it (chapter 56)
KEY_PARTS = []            # functions(type, typing) -> the types in a type of the library, for which a key waits, None for a type not theirs (chapter 73: Option)
POOL_PARTS = []           # the same for a type that is no key: only a pool on the CPU waits for them (COLL-73; chapter 95: Clip)


@typer('for-each')
def type_for_each(node, t):
    """The names get the elements of their collections (EACH-02), the index is an Int (EACH-09), the key is a key
    (EACH-20 to EACH-24); the result is Unit where the body is (EFFECT-05), else of the kind of the first collection (EACH-03)."""
    pairs, options, body = each_parts(node)
    kinds, places = [], [t.binding(node.path, i) for i in range(len(pairs))]
    for i, (name, collection) in enumerate(pairs):
        kinds.append(type_of(collection, t))
        one = element_of(kinds[-1], collection, t, binder_type(name, t, WAITS))
        if places[i] is not None:                         # _ binds nothing (EACH-40)
            t.own[places[i]] = one
    b = t.binding(node.path, len(pairs))
    if b is not None:
        t.own[b] = INT
    if ':key' in options:
        key(type_of(options[':key'], t), options[':key'], t)
    inner, element, result = body_type(body, t), t.var(node.line), t.var(node.line, left=WAITS)
    others = {v for b in {**t.own, **t.wanted} if b not in places
              for typ in [t.own.get(b, ANY)] + [got for got, _ in t.wanted.get(b, [])] for v in open_vars(typ)}
    gives = [b for b in places for got, _ in t.wanted.get(b, [])          # an element as it is, of a type no other name may still fix: no Unit
             if resolved(got) is resolved(inner) and not others & {*open_vars(t.own[b])}]

    def ready():
        whole = seen(inner, t)
        return (gives or not isinstance(whole, Var) or whole.number) and collection_kind_of(kinds[0], t) is not None

    def check():
        whole, first, wanted = seen(inner, t), collection_kind_of(kinds[0], t), seen(result, t)
        if wanted == UNIT_TYPE and (whole == ANY or whole in left_to_holes(node.path, t)):     # an expression there may be one (TYPE-35)
            whole = UNIT_TYPE
        if first == ANY.name and getattr(wanted, 'name', '') in ('Pool', 'Events'):
            first = wanted.name
        on_gpu = first == 'Pool' and whole != UNIT_TYPE and pool_on_gpu(pairs[0][1], t)
        unify(element, texel_view(whole, t) if on_gpu else whole, t.trail)    # the body is a GPU body: a value on the GPU is its texel (GPU-79)
        if whole == UNIT_TYPE:
            t.becomes(UNIT_TYPE, result, node)
        elif first == ANY.name and node not in gives:
            t.becomes(t.listed(element, node), result, node)     # of what nobody knows: a list or events, as its uses say later
        elif first:
            t.becomes(Con(first if first in ('Pool', 'Events') else 'List', (element,)), result, node)
        else:
            t.give_up(result)                             # E-TYP-07 (element_of) or a hole: no kind for the result (TYPE-30), or it may still be Unit
        if whole != UNIT_TYPE and first == 'Pool':
            fixed_size(element, body[-1], on_gpu, t)
    t.soon(check, ready)
    t.at_end.append(lambda: gives.append(node))           # nothing made a Unit of it, and what stands outside may still fix it (TYPE-01)
    no_function(inner, body[-1], t, 'E-FUNKTION-02', element)
    return result


def is_key(whole, t):
    return whole in (INT, STRING, ID, ANY) or any(k(whole, t) for k in KEYS)


def key(got, node, t):
    """Keys are Int, String, Id and enums whose payloads are keys (EACH-20, EACH-21, EACH-24); any other type is E-TYP-02 (EACH-22)."""
    def check():
        whole = seen(got, t)
        if not is_key(whole, t):
            t.report('E-TYP-02', t.origin(node).line, f'{show_type(whole)} ist kein Schlüssel')
            t.give_up(whole)

    t.soon(check, lambda: known_within(got, t))


def known_within(typ, t, within=KEY_PARTS):
    """Is the type known, and in an Option or a Result also what stands in it?"""
    whole = seen(typ, t)
    return not isinstance(whole, Var) and all(known_within(part, t, within) for parts in within for part in parts(whole, t) or ())


PARTS = []                # functions(type, typing) -> the types of its fields or payloads, None for a type not theirs (chapter 56)
HOLDERS = []              # the same for a type that is no enum and no record, which no pool carries (COLL-73; chapter 85: Pair)


def types_held(typ, t, met=(), functions=False):
    """A type and every type a value of it holds: in an element, in a field or in a payload; a function holds none, but
    functions asks for what it takes and gives, too. A type that holds itself in a list is met once."""
    typ = resolved(typ)
    if not isinstance(typ, Con) or typ in met:
        return []
    parts = [*typ.args, *(part for of in PARTS for part in of(typ, t) or ())] if functions or typ.name != 'Fn' else []
    return [typ] + [inner for part in parts for inner in types_held(part, t, (*met, typ), functions)]


def unfixed(typ, t, met=(), kinds=('List', 'Pool', 'Events', 'Fn', 'Map', 'Curve', 'Mesh', 'Layout', 'Anim', 'Score')):
    """A part of the type without a fixed size: a collection, a function, a curve, a mesh, a text that is set, an
    animation or a score (DRAW-01, DRAW-16, LETTER-08, ANIM-01, SCORE-01), also in a field, in a payload or behind Some; None if there is none. A type that holds itself has its finding
    already (TYPE-11)."""
    typ = resolved(typ)
    if not isinstance(typ, Con) or typ in met:
        return None
    if typ.name in kinds:
        return typ
    for parts in PARTS + HOLDERS + KEY_PARTS + POOL_PARTS:
        for part in parts(typ, t) or ():
            found = unfixed(part, t, (*met, typ), kinds)
            if found is not None:
                return found
    return None


TEXEL_TYPES = []          # the texel types that are no enum and no record (chapter 67)
POOLED_TYPES = []         # what a pool on the CPU carries besides (chapter 64)
RECORDS = [lambda typ, t: typ == NEW]     # functions(type, typing) -> True for a type that is a texel type where its parts are: a record, an enum without payload (chapter 56)


def no_texel(typ, t, also=(), met=()):
    """A part of this type that is neither a texel type (RASTER-90) nor one of also; with POOLED_TYPES an enum with
    payloads may stand there too, as in a pool on the CPU (COLL-73). None if there is no such part. A type that holds
    itself has its finding already (TYPE-11)."""
    typ = resolved(typ)
    if not isinstance(typ, Con) or typ in met or typ == ANY or typ in TEXEL_TYPES or typ in also:
        return None
    kinds = [parts(typ, t) for parts in PARTS + KEY_PARTS + POOL_PARTS]
    if not (any(record(typ, t) for record in RECORDS) or also is POOLED_TYPES and any(k is not None for k in kinds)):
        return typ
    return next((found for k in kinds for part in k or () for found in [no_texel(part, t, also, (*met, typ))] if found is not None), None)


def texel_variables(typ, sig):
    """The type variables that stand behind Texture, Volume or GpuValue in this type of a signature."""
    typ = resolved(typ)
    behind = variables_in(typ.args[0], sig) if shape(typ) else set()
    return behind.union(*(texel_variables(part, sig) for part in typ.args))


def types_of_signature(sig):
    return [*sig.positional, *(typ for typ, value in sig.named.values()), sig.result]


def texel_variables_of(sig):
    return set().union(*(texel_variables(typ, sig) for typ in types_of_signature(sig)))


def no_texel_at(typ, node, t):
    """no_texel for the type of what stands at this node: In the body of a defop, a type variable its signature puts behind
    Texture, Volume or GpuValue stands for a texel type (RASTER-88)."""
    part = no_texel(typ, t)
    inside = part is not None and any(lies_in(node.path, place) and part.name in texel_variables_of(sig) for place, sig in t.signatures.items())
    return None if inside else part


POOL_KINDS = []           # functions(node, typing) -> does the pool there lie on the GPU, None where they do not know it (chapter 64)


def pool_on_gpu(node, t):
    return next((on_gpu for on_gpu in (f(node, t) for f in POOL_KINDS) if on_gpu is not None), None)


def fixed_size(typ, node, on_gpu, t):
    """A pool carries values of a fixed size (COLL-15): on the GPU texel types, where GPU-33 names the code of an Id in
    a record, on the CPU what COLL-73 names. Where on_gpu is None, it may lie on either, and only what neither carries is
    wrong (FIND-02): a texel of the GPU counts there as the value in it."""
    def unfit(whole, gpu):
        return whole if gpu and whole == ID else no_texel(whole, t, (ID,) if gpu else POOLED_TYPES)

    def check():
        whole = seen(typ, t)
        part = unfit(whole, on_gpu)
        if part is not None and (on_gpu is not None or unfit(texel_view(whole, t), on_gpu) is not None):
            t.report('E-TYP-09', t.origin(node).line, f'dieser Pool trägt nur Werte fester Größe, nicht {show_type(part)}')
    t.soon(check, lambda: known_within(typ, t, KEY_PARTS if on_gpu else KEY_PARTS + POOL_PARTS))
```

An der Stelle eines Typs steht ein Typ, den entschiedener Text nennt, ein Typ, den das Programm definiert, oder in der Signatur eines `defop` oder Interfaces eine Typvariable ([[TYPE-08]], [[TYPE-09]]); bei jedem anderen großgeschriebenen Namen hält das Modell an `library` an. Ein `defop` ist generisch: Jeder Gebrauch bekommt frische Typen für seine Typvariablen ([[ADR-0063]], Z4). Für den Lauf gibt das Kapitel jedem Ausdruck seinen Typ mit (`TYPED` in [[20-expressions]]): Ein Zahlliteral ohne Punkt, dessen Typ `Float` ist, ist dann ein `Float`.

Einer dieser Typen ist `Id` ([[IFACE-01]], [[COLL-15]], [[EACH-21]]); einen Wert davon geben `event-id`, `new-id` und `id-of` ([[75-identity]]). Ein `Id` vergleicht von selbst, und es ist ein Schlüssel:

```fuga clean value=2
(defop gleich [(a Id) (b Id)] -> Bool
  (= a b))
2
```

```fuga finding=W-HINWEIS-01@2 value=2
(defop zaehlen [(xs (List Id))] -> Int
  (count (for-each [x xs :key x] 1)))
2
```
```python
def is_variable(typ):
    """A type variable of a signature: a type named with a small letter first (TYPE-08)."""
    return isinstance(typ, Con) and not typ.args and small(typ.name)


def type_variables(typ):
    """The type variables of a signature in a type, as far as it is known."""
    typ = resolved(typ)
    return [typ] if is_variable(typ) else [v for a in getattr(typ, 'args', ()) for v in type_variables(a)]


KNOWN = ('Int', 'Float', 'Bool', 'String', 'Keyword', 'Unit', 'Id')
TYPE_HEADS = ('List', 'Fn', 'Events', 'Pool', 'Seq')   # the heads of types written with arguments that the model knows (T3, MOD-54)
WITH_ONE_TYPE = ['List', 'Events', *RASTERS]                    # the heads of types written with one type as argument (chapter 73: Option)
WITH_TWO_TYPES = []                                    # the heads of types written with two types as arguments (chapter 85: Pair, Map)
LEFT_OUT = {}             # the name of a type of both -> the type that is meant where only the first is written; with another number of types it is no type (chapter 88: Result)
LIBRARY_TYPES = {}        # name -> the type of a name the library gives a type (chapter 73)
NAMED = []                # functions(name, typing) -> True where the program defines a type of this name (chapters 56, 59)
WAITING_TYPES = []        # functions(name) -> True where a type of this name waits for what another chapter reports or asks (chapter 70)
BARE_TYPES = {}           # name -> function(node, typing) giving the type where a type of the library that needs an argument stands without it (chapter 77)
WRITTEN = []              # functions(type, node, typing) told of each type written with one type or two as arguments (chapters 77, 85)


def written_head(node):
    """The name of a written type, with or without types as arguments."""
    return text_of(node.items[0]) if is_call(node) else text_of(node)


def type_from(node, t, rigid=None):
    """The type written at the place of a type (T3). rigid: the type variables of a defop or an interface by name;
    None where no type variable may stand (TYPE-09)."""
    waiting = any(waits(written_head(node)) for waits in WAITING_TYPES)
    if is_name(node) and waiting or not waiting and written_head(node) in t.facts.notes.get('like-holes', ()):    # (x/T Int) is no type (FAIL-42)
        return ANY
    if is_name(node) and node.text in KNOWN:
        return Con(node.text)
    if is_name(node) and node.text in BARE_TYPES and not any(named(node.text, t) for named in NAMED):
        return BARE_TYPES[node.text](node, t)
    if is_name(node) and node.text in LIBRARY_TYPES and not any(named(node.text, t) for named in NAMED):
        return LIBRARY_TYPES[node.text]
    if is_name(node) and small(node.text) and rigid is not None:
        return rigid.setdefault(node.text, Con(node.text))    # a type variable: it stands for one type, whichever (TYPE-08)
    if is_name(node) and any(named(node.text, t) for named in NAMED):
        return Con(node.text)
    if is_name(node) and capital(node.text) and node.text not in ('Op', 'Seq', *LEFT_OUT):
        leave_open(t.facts, 'library', f'Typ {node.text} in Zeile {node.line}')    # NM: whether the library brings it
        return ANY
    if is_call(node) and is_name(node.items[0]):
        head, args = node.items[0].text, node.items[1:]
        if (head, len(args)) in [(h, 1) for h in WITH_ONE_TYPE] + [(h, 2) for h in WITH_TWO_TYPES] and not any(named(head, t) for named in NAMED):
            typ = Con(head, tuple(type_from(a, t, rigid) for a in args) + ((LEFT_OUT[head],) if head in LEFT_OUT and len(args) == 1 else ()))
            for told in WRITTEN:
                told(typ, node, t)
            return typ
        if head in BARE_TYPES and not args and not any(named(head, t) for named in NAMED):
            return BARE_TYPES[head](node, t)
        if head == 'List':
            t.report('E-TYP-03', node.line, f'der Typ einer Liste trägt weder Größe noch Grenze: {text_of(node)}; Vorschlag: bounded')
            return ANY
        if head == 'Fn' and len(args) == 2 and isinstance(args[0], Seq) and args[0].open == '[':
            return fn_type([type_from(a, t, rigid) for a in args[0].items], type_from(args[1], t, rigid))
        if capital(head) and head not in ('Op', 'Seq', 'Fn', *KNOWN, *LEFT_OUT) and not any(named(head, t) for named in NAMED):
            leave_open(t.facts, 'library', f'Typ {text_of(node)} in Zeile {node.line}')    # a size only there (TYPE-14)
            return ANY
    if not (is_blank(node) and is_declaration(t.facts.top[node.path[0]])):
        t.report('E-TYP-03', node.line, f'{text_of(node)} ist kein Typ')
    return ANY


def lower_names(node):
    """The names written in lowercase in a type, as deep as they stand."""
    if is_name(node) and small(node.text):
        yield node
    for item in getattr(node, 'items', ()):
        yield from lower_names(item)


def substituted(typ, fresh):
    """The type with each type variable replaced by what fresh gives for it."""
    typ = resolved(typ)
    if isinstance(typ, Var):
        return typ                                       # nothing has fixed it
    if typ.args:
        return Con(typ.name, tuple(substituted(a, fresh) for a in typ.args))
    return fresh.get(typ.name, typ)


@dataclass
class Signature:
    """What a defop or a method takes and gives."""
    name: str
    positional: list          # the types of the positional parameters
    named: dict               # keyword -> (type, the default as written, or None)
    result: object
    rigid: dict               # the type variables by name
    where: list = field(default_factory=list)    # (interface, name of a type variable) from :where (IFACE-03)
    function: str = 'E-FUNKTION-03'    # the code of a function for a type variable; what keeps it in a cell says E-FUNKTION-02 (83-state-operators)


WHERE = []                # functions(interface, type, call, typing) that check what :where asks of a type at a call (chapter 59)


ANSWERS = []              # functions(signature, the types of its type variables by name, call, typing) that ask more of them (chapter 67)


def instantiate(sig, node, t):
    """Fresh types for the type variables at one use (Z4). The run reads them again at the place of the use (59-interfaces)."""
    fresh = t.facts.notes.setdefault('instantiated', {})[node.path] = {name: t.var(node.line, left='call') for name in sig.rigid}
    return fresh


def answer_for(sig, fresh, node, t):
    """What a use asks of the types its type variables stand for: none is a function (E-FUNKTION-03), and what :where says."""
    for name, v in fresh.items():
        def check(v=v, name=name):
            if seen(v, t).name == 'Fn':
                t.report(sig.function, node.line, f'die Typvariable {name} von {sig.name} steht für eine Funktion')
                if sig.function == 'E-FUNKTION-02':
                    t.give_up(seen(v, t))                 # as at a prev, which keeps no function either
        t.known(v, check)
    for interface, name in sig.where:
        if name in fresh:                                 # else it stands only in a type written wrong (E-TYP-03)
            for need in WHERE:
                need(interface, fresh[name], node, t)
    for answer in ANSWERS:
        answer(sig, fresh, node, t)


def misfit(sig, args):
    """What of a call does not fit the parameters: positional arguments first and complete, then named ones (K1 Regel
    2); None where all of it fits. A named parameter that is missing takes its default (N6)."""
    n, rest, given = len(sig.positional), args[len(sig.positional):], []
    if len(args) < n:
        return f'{sig.name} hat {n} positionelle Parameter'
    while rest:
        word = rest[0]
        if not is_keyword(word) or word.text not in sig.named or word.text in given or len(rest) < 2:
            return f'{text_of(word)} passt nicht zu den Parametern von {sig.name}'
        given.append(word.text)
        rest = rest[2:]
    return next((f'{sig.name} braucht {word}' for word, (typ, value) in sig.named.items() if value is None and word not in given), None)


def variables_in(typ, sig):
    """The type variables of a signature in one of its types."""
    return {typ.name} & set(sig.rigid) | {name for a in typ.args for name in variables_in(a, sig)}


def call_with(sig, node, t, choose=None, pure=False):
    """A call of a defop: what does not fit the parameters is E-AUFRUF-01 (N10, N11), and then each argument is looked at
    for itself (FIND-16). A type variable at an argument that does not fit stands for nothing the call may be asked for.
    A texel operator takes rasters as well (RASTER-31); choose: function(the arguments as (the type of the parameter, the
    type given), fit) that says itself whether the call is lifted (chapter 59). A pure one of the library takes events as
    a list (listed)."""
    fresh, args, n, wrong = instantiate(sig, node, t), node.items[1:], len(sig.positional), misfit(sig, node.items[1:])
    if wrong is not None:
        t.miscalled(node, wrong)
        each_alone([a for a in args if not is_keyword(a)], t)
        return substituted(sig.result, dict.fromkeys(fresh, ANY))
    placed = [(p, a, f'ein Argument von {sig.name}') for p, a in zip(sig.positional, args)]
    placed += [(sig.named[word.text][0], a, f'{word.text} von {sig.name}') for word, a in zip(args[n::2], args[n + 1::2])]
    given = [type_of(a, t) for p, a, what in placed]

    def fit(lifts):
        """The type of the call where it is lifted, or where it is not."""
        known = dict(fresh)
        for (p, a, what), got in zip(placed, given):
            want = substituted(p, fresh)
            if pure and p.name == 'List':
                want = t.listed(want.args[0], node)
            if not t.expect(want, texel_view(got, t) if lifts else got, a, what):
                known.update(dict.fromkeys(variables_in(p, sig), ANY))
        answer_for(sig, known, node, t)
        if lifts and any(shape(got) != '' for got in given) and any(unfixed(typ, t, kinds=(ANY.name,)) for typ in types_of_signature(sig)):
            return ANY                                    # whether a type only the library knows is a texel type, the checker does not know (FIND-03)
        return per_texel(substituted(sig.result, known), given, node, t) if lifts else substituted(sig.result, known)
    return fit(texel_operator(sig, t)) if choose is None else choose([(p, got) for (p, a, what), got in zip(placed, given)], fit)


def texel_operator(sig, t):
    """Does it take and give only texel types (RASTER-31)? A type variable stands for any type, so for a raster too
    (RASTER-87)."""
    return all(no_texel(typ, t) is None for typ in types_of_signature(sig))


def signature_of(node, t):
    """The Signature of a defop as its text writes it."""
    name, params, result, body = defop_parts(node)
    rigid = {}
    positional, named = param_parts(params)
    sig = Signature(name.text, [type_from(p.items[1], t, rigid) for p in positional],
                    {word.text: (type_from(p.items[1], t, rigid), p.items[3] if len(p.items) == 4 else None) for word, p in named},
                    type_from(result, t, rigid), rigid)
    return sig


def declare_defops(t):
    for node, b in t.facts.notes.get('defops', []):
        if any(n is node for n in t.facts.notes.get('defop-bodies', [])):
            sig = t.signatures[node.path] = signature_of(node, t)
            if b is not None:                             # None: the name _ (DEFOP-11)
                t.schemes[b] = lambda use, sig=sig: as_value(sig, use, t)
                t.callers[b] = lambda call, t, sig=sig: call_with(sig, call, t)


def as_value(sig, node, t):
    """The bare name of a defop or of a method: a function of its positional parameters; with a named parameter that has no default,
    it fits no function type (Z1.13)."""
    missing = [word for word, (typ, value) in sig.named.items() if value is None]
    if missing:
        t.report('E-TYP-09', node.line, f'{sig.name} passt an keinen Funktionstyp: {missing[0]} hat keine Vorgabe')
        return ANY
    fresh = instantiate(sig, node, t)
    answer_for(sig, fresh, node, t)
    return substituted(fn_type(sig.positional, sig.result), fresh)


def define_defops(t):
    """The body of a defop with its parameters and its result typed as its signature says (TYPE-05)."""
    for node, b in t.facts.notes.get('defops', []):
        if node.path in t.signatures:
            sig, params = t.signatures[node.path], defop_parts(node)[1]
            positional, named = param_parts(params)
            for p, typ in zip(positional, sig.positional):
                t.own[t.binding(node.path, params.index(p))] = typ
            for word, p in named:
                t.own[t.binding(node.path, params.index(p))] = sig.named[word.text][0]
                if len(p.items) == 4:
                    default(p.items[3], sig.named[word.text][0], t)
            body = split_options(defop_parts(node)[3])[1]
            t.expect(sig.result, body_type(body, t), body[-1], f'das Ergebnis von {sig.name}')


def default(value, typ, t):
    """A default has the type of its parameter (TYPE-05); what it may not do, DEFOP-38 and DEFOP-39 say."""
    t.expect(typ, type_of(value, t), value, 'der Vorgabewert')


DECLARE.append(declare_defops)
DEFINE.append(define_defops)


@functools.lru_cache(maxsize=32)
def types_in(trees):
    """For the run: the type of each expression, by its place, as show_type writes it; a number that a hole leaves open is
    an Int there (TYPE-39)."""
    t = typing(facts_of(trees))
    return {path: show_type(typ) for path, typ in t.types.items()} | {node.path: 'Int' for node, v in t.literals if resolved(v) == ANY}


TYPED.append(types_in)
TYPINGS.append(lambda facts: list(typing(facts).found.values()))
```

## Woher ein Typ kommt

![[TYPE-01]]

![[TYPE-02]]

![[TYPE-03]]

![[TYPE-04]]

![[TYPE-16]]

![[TYPE-18]]

![[TYPE-19]]

![[TYPE-13]]

![[TYPE-29]]

![[NR-39]]

## Wo ein Typ erwartet wird

![[TYPE-05]]

![[NR-45]]

![[TYPE-24]]

![[TYPE-25]]

## Wo ein Befund der Typen steht

![[TYPE-26]]

![[TYPE-27]]

![[TYPE-28]]

![[TYPE-37]]

![[TYPE-38]]

![[TYPE-32]]

## Was nach einem Fehler gilt

![[TYPE-20]]

![[TYPE-30]]

![[TYPE-31]]

![[TYPE-21]]

![[TYPE-22]]

![[TYPE-23]]

![[TYPE-33]]

## Löcher

![[TYPE-06]]

![[TYPE-35]]

![[TYPE-39]]

![[TYPE-36]]

![[TYPE-34]]

Ein Name, dessen Ausdruck so einen Typ hat, gibt ihn an jedem Gebrauch; gebraucht ist er trotzdem, und ein `fn` in seinem Ausdruck ist keiner, den niemand benutzt ([[FN-08]]). `(sum (fn [y] 1))` und `(let [n (sum (fn [y] 1))] n)` bekommen denselben Befund ([[ZS-22]]); für `y` kommt keiner dazu, denn der `fn` hat schon seinen ([[TYPE-20]]):

```fuga finding=E-TYP-07@1
(let [n (sum (fn [y] 1))] n)
```

Neben `E-FUNKTION-03` bleibt der Befund für `y` stehen ([[TYPE-29]]), auch in einem Namen, dessen Typ das Modell nicht kennt. Was ein `Volume` ist, weiß es nicht, und dort hält es an:

```fuga finding=E-FUNKTION-03@2,E-TYP-01@2 open=library
(defop wolke [(x t)] -> Volume (dunst x))
(let [n (wolke (fn [y] 1))] n)
```

## An der Stelle eines Typs

„Typparameter“ (F5 und P1 in [[ADR-0036]]) und „Typvariable“ (Z10, `kern.md` 3 Nr. 5) meinen dasselbe: einen kleingeschriebenen Namen an der Stelle eines Typs in der Signatur eines `defop` oder Interfaces, wie `t` in `(definterface Lerp [t] …)`.

![[TYPE-08]]

![[TYPE-17]]

![[TYPE-09]]

![[TYPE-10]]

![[TYPE-11]]

![[TYPE-14]]

![[TYPE-15]]
