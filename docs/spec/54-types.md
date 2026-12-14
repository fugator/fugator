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

Woher ein Ausdruck seinen Typ bekommt, wo ein Typ erwartet wird und was an der Stelle eines Typs stehen darf. Die Sätze stehen in [[ADR-0036]] und [[ADR-0063]]; welchen Typ eine Zahl hat, sagt [[ADR-0017]] ([[NUM-05]] bis [[NUM-09]]).

## Wie das Modell Typen bestimmt

Der Prüfer bestimmt die Typen eines Programms einmal, bevor es läuft, nach [[TYPE-01]] und [[TYPE-02]]: Innerhalb eines Ausdrucks werden sie gemeinsam bestimmt, und ein Name hat einen Typ für alle seine Gebräuche. Ein Typ, den noch nichts festlegt, ist eine Variable (`Var`); ein bekannter Typ hat einen Namen und Argumente (`Con`), etwa `(List Int)`. Zwei Typen werden eins (`unify`), oder sie passen nicht zueinander; dann gibt es einen Befund an der Stelle, an der ein Typ erwartet wird. Je Code und Zeile meldet der Prüfer der Typen einen Befund, auch wo in einer Zeile zwei Fehler gleicher Art stehen; kein Satz sagt das, es ist eine Lesart ([[ADR-0063]]). So kommt, was aus einem Fehler folgt, etwa der Typ der Zweige nach einem falschen `not` in `(if true 1 (not 3))`, nicht dazu, denn es steht in derselben Zeile. Das gilt nur für die Befunde des Prüfers der Typen; was andere Regeln melden, fasst er nicht zusammen. Ein Loch und was nur die Bibliothek kennt, haben den Typ `ANY`: Er passt zu jedem und legt keinen fest ([[TYPE-06]], Kasten `library` in [[20-expressions]]).

```python
@dataclass(eq=False)
class Var:
    """A type that is not known yet."""
    line: int
    number: bool = False      # only Int or Float may stand for it: a number literal without a point, an operand of + - * / <
    use: object = None        # for the type one use of a name needs, the Binding; it gets its meaning when the uses meet (TYPE-02)
    to: object = None         # the type it stands for, once known


@dataclass(frozen=True)
class Con:
    """A known type: its name and its arguments, such as (List Int) or (Fn [Int] Float)."""
    name: str
    args: tuple = ()
    raster: bool = field(default=False, compare=False)    # ANY for a raster, whose type the checker does not know (chapter 67)


INT, FLOAT, BOOL, STRING, KEYWORD, UNIT_TYPE, ID = (Con(n) for n in ('Int', 'Float', 'Bool', 'String', 'Keyword', 'Unit', 'Id'))
ANY = Con('?')                # a hole, or what only the library knows: it fits every type and fixes none


def fn_type(params, result):
    return Con('Fn', tuple(params) + (result,))


def list_type(element):
    return Con('List', (element,))


def resolved(t):
    while isinstance(t, Var) and t.to is not None:
        t = t.to
    return t


def seen(typ, t):
    """A type as far as it is known now: an open use of a name shows the type of the name, which its uses meet only
    at the end (TYPE-02)."""
    typ = resolved(typ)
    while isinstance(typ, Var) and typ.use and typ.use in t.own and resolved(t.own[typ.use]) is not typ:
        typ = resolved(t.own[typ.use])
    return typ


def occurs(v, t):
    t = resolved(t)
    return t is v or isinstance(t, Con) and any(occurs(v, a) for a in t.args)


def unify(a, b, trail):
    """Make the two types one; all or nothing. The trail remembers each step, so that it can be undone."""
    mark = len(trail)
    if joined(a, b, trail):
        return True
    undo(trail, mark)
    return False


def joined(a, b, trail):
    a, b = resolved(a), resolved(b)
    if a is b:
        return True
    if isinstance(b, Var) and not isinstance(a, Var):
        a, b = b, a
    if isinstance(a, Var):
        if isinstance(b, Var) and a.number and not b.number:
            trail.append((b, 'number', False))
            b.number = True
        if occurs(a, b) or a.number and not isinstance(b, Var) and b not in (INT, FLOAT, ANY):
            return False
        trail.append((a, 'to', None))
        a.to = b
        return True
    if a == ANY or b == ANY:
        for v in open_vars(b if a == ANY else a):       # what meets a hole or the library is fixed by nothing else
            trail.append((v, 'to', None))
            v.to = ANY
        return True
    return a.name == b.name and len(a.args) == len(b.args) and all(joined(x, y, trail) for x, y in zip(a.args, b.args))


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
        return [t]
    return [v for a in t.args for v in open_vars(a)]


def show_type(t):
    t = resolved(t)
    if isinstance(t, Var):
        return '?'
    if t.name == 'Fn':
        return f"(Fn [{' '.join(show_type(a) for a in t.args[:-1])}] {show_type(t.args[-1])})"
    if t.args:
        return f"({t.name} {' '.join(show_type(a) for a in t.args)})"
    return t.name


@dataclass
class Typing:
    """What the checker learns about the types of one program."""
    facts: object
    use_at: dict                                            # path -> the Use of the name there
    vars: list = field(default_factory=list)                # every Var, in the order they arose
    own: dict = field(default_factory=dict)                 # binding -> the type its expression or its place gives it
    wanted: dict = field(default_factory=dict)              # binding -> [(the type a use needs, line, code)]
    schemes: dict = field(default_factory=dict)             # binding -> function(use) giving a fresh type of a defop at each use (Z4)
    signatures: dict = field(default_factory=dict)          # binding -> the Signature of a defop
    callers: dict = field(default_factory=dict)             # binding -> function(call, typing) typing a call of a defop, a record or a case
    fns: set = field(default_factory=set)                   # the bindings of a let whose expression is a fn (FN-10)
    types: dict = field(default_factory=dict)               # path -> the type of the expression there
    literals: list = field(default_factory=list)            # (node, Var) for each number literal without a point
    later: list = field(default_factory=list)               # functions() -> True once they could check what waits for a type
    found: dict = field(default_factory=dict)               # (code, line) -> Finding, one per line and code
    trail: list = field(default_factory=list)
    exempt: list = field(default_factory=list)              # paths of fn that nobody uses: what they leave open is no error (N1)
    bound: dict = field(default_factory=dict)               # (place, index) -> the Binding of a name there
    met: set = field(default_factory=set)                   # the bindings whose uses have met (in a start value)
    codes: dict = field(default_factory=dict)               # path -> the code of a name that does not fit there, where it is not E-TYP-09
    main: object = None                                     # the type of the value of main
    besides: list = field(default_factory=list)             # ([node], line, what) where the types of these nodes must fit together

    def binding(self, place, index):
        if not self.bound:
            self.bound.update({(b.place, b.index): b for b in self.facts.bindings})
        return self.bound.get((place, index))

    def var(self, line, number=False, use=False):
        v = Var(line, number, use)
        self.vars.append(v)
        return v

    def report(self, code, line, text):
        self.found.setdefault((code, line), Finding(code, line, text))

    def expect(self, want, got, line, text, code='E-TYP-09'):
        """At this place a type is expected; is it another, that is a finding."""
        if not unify(want, got, self.trail):
            code = mismatch(want, got, code)
            self.report(code, line, f'{text}: erwartet {show_type(want)}, ist {show_type(got)}')
            self.give_up(want, got)
            return False
        return True

    def soon(self, check):
        """A check that needs a type: now, if the type is known, else once it is (settle)."""
        if not check():
            self.later.append(check)

    def unknown_beside(self, nodes, line, what):
        """The types of these nodes must fit together; whether one is a type the checker does not know, the end of the
        typing asks (beside_unknown)."""
        self.besides.append((nodes, line, what))

    def give_up(self, *types):
        """After a finding, what is still open in these types is fixed by nothing else: no second finding follows from it."""
        for typ in types:
            for v in open_vars(typ):
                unify(v, ANY, self.trail)


CALL = 'call'             # the code at the head of a call: E-TYP-09, but E-AUFRUF-01 where the number of arguments differs


def mismatch(want, got, code):
    """The code of a type that does not fit: an element where a collection is expected (E-TYP-07), a collection where
    an element is expected (E-TYP-06), at the head of a call another number of arguments than its function has
    parameters (E-AUFRUF-01), otherwise code.
    A code of its own at the place, such as E-TYP-08 before the last expression, comes first."""
    called, code = code == CALL, 'E-TYP-09' if code == CALL else code
    if code != 'E-TYP-09':
        return code
    want, got = resolved(want), resolved(got)
    many = ('List', 'Pool')
    if isinstance(want, Con) and want.name in many and not (isinstance(got, Con) and got.name in many):
        return 'E-TYP-07'
    if isinstance(got, Con) and got.name in many and not (isinstance(want, Con) and want.name in many):
        return 'E-TYP-06'
    if called and isinstance(want, Con) and isinstance(got, Con) and want.name == got.name == 'Fn' and len(want.args) != len(got.args):
        return 'E-AUFRUF-01'
    return code
```

Jeder Ausdruck bekommt seinen Typ, wie `scan` in [[20-expressions]] ihn liest: ein Zahlliteral ohne Punkt einen Typ, für den nur `Int` oder `Float` stehen kann ([[NUM-08]]), ein Name den Typ, den dieser Gebrauch braucht, eine Form oder eine Operation eines späteren Kapitels den, den ihr Eintrag in `TYPERS` sagt, ein Operator aus [[20-expressions]] den seiner Signatur ([[NUM-05]] bis [[NUM-09]]; `not` nimmt einen `Bool`, wie das Dokument zu [[ADR-0063]] am Beispiel `(if true 1 (not 3))` von [[IF-03]] sagt). `=` und `<` vergleichen zwei Werte eines Typs; steht eine Sammlung neben einem Element, ist es `E-TYP-06` an der Sammlung ([[COLL-03]]). `<` vergleicht Zahlen ([[NUM-07]]); an Funktionen ist es wie `=` `E-FUNKTION-04` ([[FN-27]]); was es an einem anderen Typ tut, etwa an `Bool`, an einer Liste oder einem Pool, sagt `Ord` der Bibliothek, und dort hält das Modell an `library` an. An einem Typparameter fragt [[NR-95]], welcher Befund gilt, wenn `:where` weder `Eq` noch `Ord` für ihn nennt. Ein Name, den nichts bindet, hält das Modell an `library` an, in jedem Zweig ([[ADR-0063]], F4). Ob ein Typ `=` hat und welches Feld ein Typ hat, prüft der Prüfer erst, wenn er den Typ kennt (`later`).

```python
TYPERS = {}               # head -> function(node, typing) giving the type of a form or of an operation of a later chapter


def typer(*heads):
    def register(fn):
        for head in heads:
            TYPERS[head] = fn
        return fn
    return register


def type_of(node, t, code='E-TYP-09'):
    """The type of one expression; it notes what it learns on the way. The code is that of a name that does not fit,
    also where the name is the last expression of a let or a do here."""
    if code != 'E-TYP-09':
        t.codes[node.path] = code
    got = typed(node, t, code)
    t.types[node.path] = got
    return got


def typed(node, t, code):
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
    if is_name(node) or begins_with_name(node):
        return of_name(node, t, code)
    if is_call(node) and (is_name(node.items[0]) or is_field_path(node.items[0])):
        return of_call(node, t)
    if isinstance(node, Seq) and node.open in BRACKETS and node.open in TYPERS:
        return TYPERS[node.open](node, t)
    return ANY                                            # a hole, or what stops the checker already (scan)


def of_name(node, t, code='E-TYP-09'):
    """A name, or a field path that begins with one (LET-07): the type this use needs, fixed when the uses meet."""
    use = t.use_at[node.path]
    if use.binding is None:
        leave_open(t.facts, 'library', f'Name {use.name} in Zeile {node.line}')    # F4: in every branch
        return ANY
    if use.how == 'forward' and not use.in_prev or circled(use, t):
        return ANY                # reported as E-NAME-01 or as a circle (LET-03, CYCLE-01); its type says nothing more
    if use.binding in t.own and resolved(t.own[use.binding]) == ANY:
        t.wanted.setdefault(use.binding, [])             # the name is used (unused)
        return fields_of(node, resolved(t.own[use.binding]), t)    # depends on a hole or on what only the library knows (TYPE-07)
    if use.binding in t.schemes:
        got = t.schemes[use.binding](node)
    else:
        got = t.var(node.line, use=use.binding)
        t.wanted.setdefault(use.binding, []).append((got, node.line, code))
    return fields_of(node, got, t)


def circled(use, t):
    """Does this use, outside a prev, lie on a circle of bindings that need each other within one tick?"""
    if 'circled' not in t.facts.notes:
        t.facts.notes['circled'] = {id(b) for circle in circles(t.facts) for b in circle}
    on = t.facts.notes['circled']
    return not use.in_prev and use.owner is not None and id(use.owner) in on and id(use.binding) in on


def fields_of(node, got, t):
    """After the name, the fields of a field path, one after the other."""
    for name in node.text.split('.')[1:]:
        got = field_type_of(got, name, node, t)
    return got


FIELD_TYPES = []          # functions(type, name, node, typing) -> the type of the field, None where they do not know the type (chapter 56)


def field_type_of(got, name, node, t):
    """The field of a value: it waits until the type of the value is known."""
    out = t.var(node.line)

    def check():
        whole = seen(got, t)
        if isinstance(whole, Var):
            return False
        for find in FIELD_TYPES:
            typ = find(whole, name, node, t)
            if typ is not None:
                t.expect(typ, out, node.line, f'das Feld {name}')
                return True
        if whole != ANY:
            t.report('E-TYP-11', node.line, f'{show_type(whole)} hat kein Feld {name}')
        unify(out, ANY, t.trail)
        return True
    t.soon(check)
    return out


def of_call(node, t):
    """A call: mirrors scan in 20-expressions, which knows what the head means."""
    text = node.items[0].text
    head = t.use_at.get(node.items[0].path)
    if head is None:                                      # a form, an operation of a later chapter, or a stop of scan
        if text in TYPERS and text in SCANNERS:
            return TYPERS[text](node, t)
        return ANY
    if head.binding in t.callers:
        return t.callers[head.binding](node, t)
    args = [type_of(a, t) for a in node.items[1:]]
    if head.binding is None:
        return operator(text, node, args, t)
    result = t.var(node.line)
    t.expect(of_name(node.items[0], t, CALL), fn_type(args, result), node.line, f'der Aufruf von {text}', CALL)
    return result


def operator(head, node, args, t):
    """The operators of chapter 20 (NUM-05 to NUM-09): + - * / on two numbers of one type, mod on two Int, < and =
    on two values of one type, < on numbers and = where the type has it, not on a Bool (IF-03 in ADR-0063)."""
    if len(args) != OPERATORS[head][0]:
        leave_open(t.facts, 'library', f'{head} mit {len(args)} Argumenten in Zeile {node.line}')    # NM: variadic operators
        return ANY
    if any(seen(a, t) == ANY for a in args):           # depends on a hole or on what only the library knows (TYPE-07)
        return next((seen(a, t) for a in args if is_raster(seen(a, t))), ANY)    # a raster stays one (RASTER-31)
    if head == 'not':
        t.expect(BOOL, args[0], node.line, 'not')
        return BOOL
    if head in ('=', '<'):
        many = [isinstance(k, Con) and k.name in ('List', 'Pool') for k in (seen(a, t) for a in args)]
        if many[0] != many[1] and all(isinstance(seen(a, t), Con) for a in args):
            t.report('E-TYP-06', node.line, f'{head}: eine Sammlung neben einem Element')    # COLL-03, also beside a name
            t.give_up(*args)
            return BOOL
        first, second = sorted(args, key=lambda a: isinstance(resolved(a), Con) and resolved(a).name in ('List', 'Pool'))
        if t.expect(first, second, node.line, head):          # a collection beside an element: E-TYP-06 (COLL-03)
            (equality if head == '=' else ordering)(args[0], node, t)
        return BOOL
    number = INT if head == 'mod' else t.var(node.line, number=True)
    for a in args:
        t.expect(number, a, node.line, head)
    return number


EQUALITY = []             # functions(type, node, typing) -> True where the type has =, False where not, ONLY_LIBRARY where only the library knows, None for a type not theirs (chapters 56, 59)
ONLY_LIBRARY = 'library'


def has_equality(whole, node, t):
    """Does a type have =? The types IFACE-01 names do, a function and Unit do not (N19), what a later chapter knows
    it says (EQUALITY); None where only the library knows, as at a list or a pool (NM)."""
    if whole in (INT, FLOAT, BOOL, STRING, KEYWORD, ID, ANY):
        return True
    for has in EQUALITY:
        answer = has(whole, node, t)
        if answer is not None:
            return None if answer == ONLY_LIBRARY else answer
    if whole.name in ('List', 'Pool'):
        return None
    return False                                          # Fn, Unit (N19), a type variable without :where


ORDER = []                # functions(type, node, typing) -> True where they answer what < does at the type (chapter 59)


def ordering(typ, node, t):
    """< compares two numbers (NUM-07), never two functions (FN-27); at another type the library's Ord says what it
    does (NM), at a type variable chapter 59 (ORDER)."""
    def check():
        whole = seen(typ, t)
        if isinstance(whole, Var):
            return False
        if whole.name == 'Fn':
            t.report('E-FUNKTION-04', node.line, 'Funktionen haben kein <')     # FN-27: functions are not compared
            return True
        if whole not in (INT, FLOAT, ANY) and not any(answer(whole, node, t) for answer in ORDER):
            leave_open(t.facts, 'library', f'< an {show_type(whole)} in Zeile {node.line}')
        return True
    t.soon(check)


def equality(typ, node, t):
    """= needs a type that has = (IFACE-01): the type waits until it is known."""
    def check():
        whole = seen(typ, t)
        if isinstance(whole, Var):
            return False
        if whole.name == 'Fn':
            t.report('E-FUNKTION-04', node.line, 'Funktionen haben kein =')
            return True
        answer = has_equality(whole, node, t)
        if answer is None:
            leave_open(t.facts, 'library', f'= an {show_type(whole)} in Zeile {node.line}')
        elif not answer:
            t.report('E-TYP-12', node.line, f'{show_type(whole)} hat kein =')
            t.give_up(whole)
        return True
    t.soon(check)
```

Ein Körper ist eine Folge von Ausdrücken, und jeder vor dem letzten hat den Typ `Unit` ([[LET-12]]). Am Ende treffen sich die Gebräuche jedes Namens mit seinem eigenen Typ ([[TYPE-02]]); passt einer nicht, steht der Befund an seiner Stelle, und passt er nur zum Ausdruck des Namens, nicht zu einem früheren Gebrauch, ist es `E-TYP-10` ([[TYPE-03]], [[FN-10]]). Ein Zahlliteral, dessen Typ dann noch offen ist, ist ein `Int` ([[NUM-08]]); was danach noch offen ist, ist `E-TYP-01` ([[TYPE-13]]).

```python
def body_type(body, t, code='E-TYP-09'):
    """A body: each expression before the last has the type Unit (LET-12); its type is that of the last."""
    for e in body[:-1]:
        t.expect(UNIT_TYPE, type_of(e, t, 'E-TYP-08'), e.line, f'{text_of(e)} steht vor dem letzten Ausdruck eines Körpers', 'E-TYP-08')
    return type_of(body[-1], t, code) if body else ANY


NAMES = []                # functions(typing) that note the names of the types the program defines (chapters 56, 59)
DECLARE = []              # functions(typing) that note the signatures, the fields and the cases the program defines
DEFINE = []               # functions(typing) that type the bodies of the definitions on the top level
UNKNOWN = []              # functions(node, facts) -> what the text shows of a raster there, (dimensions, kind of its texels or None); None where it shows none (chapter 67)


def typing(facts):
    """The types of the program, once for all rules: (findings, the number literals that are Float)."""
    if 'typing' not in facts.notes:
        t = Typing(facts, {use.path: use for use in facts.uses})
        for step in NAMES + DECLARE + DEFINE:
            step(t)
        main = t.main = body_type(expressions(facts.top), t)
        settle(t)
        if has_function(main) and not t.found:          # an error already: wrong under each answer
            leave_open(facts, 'NR-93', 'der Wert von main ist eine Funktion')
        facts.notes['typing'] = t
        beside_unknown(t)                               # what the text shows may ask for the types (chapter 66)
    return facts.notes['typing']


def beside_unknown(t):
    """A raster has a type the checker does not know (box raster-signatures in 67-rasters): where one stands among
    values whose types must fit together, the checker cannot say whether they do, and the model stops, beside a
    finding too, which it is sure of; unless all are rasters whose dimensions and texels the text shows alike. A raster
    is what the text shows as one, or what has the type of one at the end."""
    for nodes, line, what in t.besides:
        if len(nodes) < 2:
            continue
        shown = [next((s for s in (f(n, t.facts) for f in UNKNOWN) if s is not None), None) for n in nodes]
        rasters = [s if s is not None else (None, None) if is_raster(final_type(n, t)) else None for n, s in zip(nodes, shown)]
        if any(r is not None for r in rasters) and not (len(set(rasters)) == 1 and None not in rasters[0]):
            leave_open(t.facts, 'raster-signatures', f'{what} in Zeile {line}: ein Raster neben einem Wert, dessen Typ dazu der Prüfer nicht sieht')


def final_type(node, t):
    """The type of an expression once the uses have met; of a name, the type of the name itself (TYPE-02)."""
    use = t.use_at.get(node.path)
    if is_name(node) and '.' not in node.text and use is not None and use.binding in t.own:
        return seen(t.own[use.binding], t)
    return seen(t.types.get(node.path, ANY), t)


def is_raster(typ):
    return isinstance(typ, Con) and typ.raster


def settle(t):
    """The uses of each name meet (TYPE-02), the checks that wait run, literals nothing fixes are Int (NUM-08), and
    what is still open is E-TYP-01 (N1)."""
    waiting(t)
    for b in t.wanted:
        if b not in t.own:
            t.own[b] = ANY                                # a name of a form the checker does not type
    for b in list(t.own):
        if b not in t.met:
            meet(b, t)
            waiting(t)
    for node, v in t.literals:
        if isinstance(resolved(v), Var):
            unify(v, INT, t.trail)
        if resolved(v) == INT and not INT_MIN <= integer(node.text) <= INT_MAX:
            leave_open(t.facts, 'NR-92', f'Literal {node.text} in Zeile {node.line} ist ein Int außerhalb des Bereichs')    # NUM-12
    waiting(t)
    unused(t)
    seen = set()
    for path, typ in t.types.items():
        if any(lies_in(path, place) for place in t.exempt):
            continue
        for v in open_vars(typ):
            if id(v) not in seen:
                seen.add(id(v))
                t.report('E-TYP-01', v.line, 'nichts legt den Typ fest')
                unify(v, ANY, t.trail)


def waiting(t):
    """Run the checks that wait for a type until none of them gets further."""
    while True:
        done = [check for check in t.later if check()]
        if not done:
            return
        t.later = [check for check in t.later if check not in done]


def meet(b, t):
    """The uses of one name meet its own type (TYPE-02). A use that does not fit is a finding at the use; does it fit
    the name's own type alone but not together with an earlier use, it is E-TYP-10 and names both lines (TYPE-03, FN-10)."""
    own, accepted, dropped, start = t.own[b], [], [], len(t.trail)
    for want, line, code in t.wanted.get(b, []):
        if unify(own, want, t.trail):
            accepted.append((want, line))
            continue
        undo(t.trail, start)
        alone = fits(own, want, t.trail)
        for earlier, _ in accepted:
            unify(own, earlier, t.trail)
        if alone:
            hint = ', Vorschlag: defop' if b in t.fns else ''
            t.report('E-TYP-10', line, f"'{b.name}' wird in Zeile {accepted[0][1]} und in Zeile {line} mit zwei Typen gebraucht{hint}")
        else:
            t.report(mismatch(want, own, code), line, f"'{b.name}': erwartet {show_type(want)}, ist {show_type(own)}")
        dropped += [want] if alone else [want, own]
        t.give_up(*dropped)


def unused(t):
    """A fn that nobody uses leaves its parameters open, and that is no error (N1)."""
    used = set(t.wanted)                                  # a use before its binding or on a circle does not count (of_name)
    t.exempt += [node.path for node, owner in t.facts.notes.get('fns', []) if owner is not None and owner not in used]
```

Die Formen aus [[30-names]] bis [[50-fn]]: `let` und `do` haben den Typ ihres Körpers, `if` den seiner Zweige ([[TYPE-04]]), deren Bedingung ein `Bool` ist ([[IF-04]]); `prev` den seiner Zelle, die ihr Startwert allein festlegt ([[PREV-07]], [[PREV-08]]); ein `fn` ist eine Funktion; ein `for-each` gibt seinen Namen die Elemente seiner Sammlungen.

```python
@typer('let')
def type_let(node, t):
    parts = let_parts(node)
    if parts is None:
        return ANY                                        # E-FORM-03 (FORM-01)
    names, exprs, body = parts
    for i, e in enumerate(exprs):
        b = t.binding(node.path, i)
        got = type_of(e, t)
        if b is not None:                                 # _ binds nothing (LET-09)
            t.own[b] = got
            if is_call(e) and e.items[0].text == 'fn':
                t.fns.add(b)
    return body_type(body, t, t.codes.get(node.path, 'E-TYP-09'))


@typer('do')
def type_do(node, t):
    if len(node.items) < 2:
        t.report('E-AUFRUF-01', node.line, 'do ohne Ausdruck')
    return no_function(body_type(node.items[1:], t, t.codes.get(node.path, 'E-TYP-09')), node, t)


@typer('if')
def type_if(node, t):
    """IF-04: the condition is a Bool; TYPE-04: the branches get their type together, the one the if has."""
    if len(node.items) != 4:
        for item in node.items[1:]:
            type_of(item, t)
        return ANY                                        # E-FORM-02 (IF-01)
    condition, then, otherwise = node.items[1:]
    t.expect(BOOL, type_of(condition, t), condition.line, 'die Bedingung des if')
    got, other = type_of(then, t), type_of(otherwise, t)
    t.unknown_beside([then, otherwise], node.line, 'die Zweige des if')
    t.expect(got, other, otherwise.line, 'die Zweige des if')
    return no_function(got, node, t)


def no_function(got, node, t, code='E-FUNKTION-01', what='gibt eine Funktion'):
    """What if, match and the other forms that choose a value give is no function (E-FUNKTION-01); a function is no
    element, no value in a cell and no payload (E-FUNKTION-02): the check waits until the type is known."""
    def check():
        if isinstance(resolved(got), Var) and resolved(got).use:
            return False                                  # a use of a name: its type is known once its uses meet (TYPE-02)
        whole = seen(got, t)
        if isinstance(whole, Var) or code != 'E-FUNKTION-01' and not has_function(whole) and open_vars(whole):
            return False
        if code == 'E-FUNKTION-01' and whole.name == 'Fn' or code != 'E-FUNKTION-01' and has_function(whole):
            t.report(code, node.line, f'{text_of(node.items[0])} {what}')
            t.give_up(whole)
        return True
    t.soon(check)
    return got


def has_function(typ):
    typ = resolved(typ)
    return isinstance(typ, Con) and (typ.name == 'Fn' or any(has_function(a) for a in typ.args))


@typer('prev')
def type_prev(node, t):
    """The start value alone gives the cell its type (PREV-07, PREV-08); what the prev writes into it is expected to
    have that type (N5), and its finding is E-TYP-05."""
    if len(node.items) != 3:
        return ANY                                        # E-ZUSTAND-02 (PREV-01)
    target, start = node.items[1:]
    cell = type_of(start, t)
    for b in list(t.own):                                 # the names bound in the start meet their uses there
        if lies_in(b.place, start.path):
            meet(b, t)
            t.met.add(b)
    waiting(t)
    if has_function(seen(cell, t)):
        t.report('E-FUNKTION-02', node.line, 'prev hält eine Funktion in einer Zelle')
        t.give_up(cell)
    for v in open_vars(cell):
        if v.number:
            unify(v, INT, t.trail)                        # a number literal without a point is an Int here (PREV-08)
        elif not v.use:                                   # what a name needs, its own type gives when the uses meet (TYPE-02)
            t.report('E-TYP-01', node.line, f'der Startwert {text_of(start)} hat keinen ganzen Typ')
            unify(v, ANY, t.trail)
    written = of_name(target, t, 'E-TYP-05') if is_name(target) else type_of(target, t)
    t.unknown_beside([start, target], node.line, 'was prev in die Zelle schreibt')
    t.expect(cell, written, node.line, 'was prev in die Zelle schreibt', 'E-TYP-05')
    return cell


@typer('reset-when', 'every-when')
def type_when(node, t):
    """The condition is a Bool (RESET-01, EVERY-01); the form has the type of its body."""
    if len(node.items) < 3:
        return ANY                                        # E-FORM-03 (FORM-01)
    t.expect(BOOL, type_of(node.items[1], t), node.items[1].line, f'die Bedingung von {node.items[0].text}')
    return no_function(body_type(node.items[2:], t), node, t)


@typer('entered?')
def type_entered(node, t):
    """(entered?) takes nothing and is a Bool (ENTER-01)."""
    for item in node.items[1:]:
        type_of(item, t)
    if len(node.items) > 1:
        t.report('E-AUFRUF-01', node.line, 'entered? nimmt kein Argument')
    return BOOL


@typer('fn')
def type_fn(node, t):
    parts = fn_parts(node)
    if parts is None:
        return ANY                                        # E-FORM-03 (FORM-01)
    params, body = parts
    types = []
    for i, p in enumerate(params):
        v = t.var(p.line)
        b = t.binding(node.path, i)
        if b is not None:
            t.own[b] = v
        types.append(v)
    return fn_type(types, body_type(body, t))


def element_of(collection, node, t, out):
    """The element type of a collection, once its type is known: of a list, a pool or events; an element where a
    collection is expected is E-TYP-07 (N23)."""
    def check():
        whole = seen(collection, t)
        if isinstance(whole, Var):
            return False
        if whole.name in ('List', 'Pool', 'Events'):
            unify(out, whole.args[0], t.trail)
        elif whole != ANY:
            t.report('E-TYP-07', node.line, f'{show_type(whole)} ist keine Sammlung')
            t.give_up(out)
        else:
            t.give_up(out)
        return True
    t.soon(check)
    return out


KEYS = []                 # functions(type, typing) -> True where the type is a key, False where not, None where they do not know it (chapter 56)


@typer('for-each')
def type_for_each(node, t):
    """The names get the elements of their collections (EACH-02), the index is an Int (EACH-09), the key is a key
    (EACH-20 to EACH-24); the result is Unit where the body is (EFFECT-05), else of the kind of the first collection (EACH-03)."""
    if not any(n is node for n in t.facts.notes.get('for-eachs', [])):
        return ANY                                        # where scan stops at it, or E-FORM-03 (FORM-01)
    pairs, options, body = each_parts(node)
    kinds = []
    for i, (name, collection) in enumerate(pairs):
        kinds.append(type_of(collection, t))
        b = t.binding(node.path, i)
        if b is not None:
            t.own[b] = element_of(kinds[-1], collection, t, t.var(name.line))
    b = t.binding(node.path, len(pairs))
    if b is not None:
        t.own[b] = INT
    if ':key' in options:
        key(type_of(options[':key'], t), options[':key'], t)
    inner = body_type(body, t)
    result = t.var(node.line)

    def check():
        whole, first = seen(inner, t), seen(kinds[0], t)
        if isinstance(whole, Var) and not whole.number or isinstance(first, Var):
            return False
        if whole == UNIT_TYPE:
            unify(result, UNIT_TYPE, t.trail)
        elif first.name == 'Pool':
            t.expect(result, Con('Pool', (inner,)), node.line, 'das Ergebnis des for-each über einen Pool')
            fixed_size(whole, node, t)
        else:
            unify(result, Con(first.name if first.name in ('List', 'Events') else 'List', (inner,)), t.trail)
        return True
    t.soon(check)
    return no_function(result, node, t, 'E-FUNKTION-02', 'hat eine Funktion als Element')


def is_key(whole, t):
    return whole in (INT, STRING, ID, ANY) or any(k(whole, t) for k in KEYS)


def key(got, node, t):
    """Keys are Int, String, Id and enums whose payloads are keys (EACH-20, EACH-21, EACH-24); any other type is E-TYP-02 (EACH-22)."""
    def check():
        whole = seen(got, t)
        if isinstance(whole, Var):
            return False
        if not is_key(whole, t):
            t.report('E-TYP-02', node.line, f'{show_type(whole)} ist kein Schlüssel')
            t.give_up(whole)
        return True
    t.soon(check)


PARTS = []                # functions(type, typing) -> the types of its fields or payloads, None for a type not theirs (chapter 56)


def unfixed(typ, t, met=(), kinds=('List', 'Pool', 'Events', 'Fn')):
    """A part of the type without a fixed size: a collection or a function, also in a field or a payload; None if
    there is none. A type that holds itself has its finding already (TYPE-11)."""
    typ = resolved(typ)
    if not isinstance(typ, Con) or typ.name in met:
        return None
    if typ.name in kinds:
        return typ
    for parts in PARTS:
        for part in parts(typ, t) or ():
            found = unfixed(part, t, (*met, typ.name), kinds)
            if found is not None:
                return found
    return None


POOLED = []               # functions(type, typing) -> True for a type a pool carries where it carries its parts (a record, chapter 56)


def unknown_in_pool(typ, t, met=()):
    """A part of a pool's element that the model does not know as a texel type or Id: no number, no Bool, no Id, no
    Unit (EFFECT-04) and no record of them (COLL-15); None if there is none."""
    typ = resolved(typ)
    if not isinstance(typ, Con) or typ.name in met or typ in (INT, FLOAT, BOOL, ID, UNIT_TYPE, ANY):
        return None
    if not any(carried(typ, t) for carried in POOLED):
        return typ
    for parts in PARTS:
        for part in parts(typ, t) or ():
            found = unknown_in_pool(part, t, (*met, typ.name))
            if found is not None:
                return found
    return None


def fixed_size(typ, node, t):
    """A pool carries values of a fixed size (COLL-15): no collection and no function, also not in a field of a record
    or a payload of an enum. Which other types are texel types the model does not know (box texel-types)."""
    def check():
        whole = seen(typ, t)
        if isinstance(whole, Var):
            return False
        part = unfixed(whole, t)
        if part is not None:
            t.report('E-TYP-09', node.line, f'ein Pool trägt Werte fester Größe, nicht {show_type(part)}')
        else:
            part = unknown_in_pool(whole, t)
            if part is not None:
                leave_open(t.facts, 'texel-types', f'ein Pool aus {show_type(whole)} in Zeile {node.line}: {show_type(part)}')
        return True
    t.soon(check)
```

An der Stelle eines Typs steht ein Typ, den entschiedener Text nennt, ein Typ, den das Programm definiert, oder in der Signatur eines `defop` oder Interfaces eine Typvariable ([[TYPE-08]], [[TYPE-09]]); bei jedem anderen großgeschriebenen Namen hält das Modell an `library` an. Ein `defop` ist generisch: Jeder Gebrauch bekommt frische Typen für seine Typvariablen ([[ADR-0063]], Z4). Für den Lauf gibt das Kapitel jedem Ausdruck seinen Typ mit (`TYPED` in [[20-expressions]]): Ein Zahlliteral ohne Punkt, dessen Typ `Float` ist, ist dann ein `Float`.

Einer dieser Typen ist `Id` ([[IFACE-01]], [[COLL-15]], [[EACH-21]]); einen Wert davon gibt nur die Bibliothek, etwa `new-id`. Ein `Id` vergleicht von selbst, und es ist ein Schlüssel:

```fuga clean value=2
(defop gleich [(a Id) (b Id)] -> Bool
  (= a b))
2
```

```fuga clean open=smallness
(defop zaehlen [(xs (List Id))] -> Int
  (count (for-each [x xs :key x] 1)))
2
```
```python
KNOWN = ('Int', 'Float', 'Bool', 'String', 'Keyword', 'Unit', 'Id')
TYPE_HEADS = ('List', 'Fn', 'Events', 'Op', 'Seq')     # the heads of types written with arguments that the model knows (T3)
NAMED = []                # functions(name, typing) -> True where the program defines a type of this name (chapters 56, 59)


def type_from(node, t, rigid=None):
    """The type written at the place of a type (T3). rigid: the type variables of a defop or an interface by name;
    None where no type variable may stand (TYPE-09)."""
    if is_name(node) and node.text in KNOWN:
        return Con(node.text)
    if is_name(node) and node.text[:1].islower() and rigid is not None:
        return rigid.setdefault(node.text, Con(node.text))    # a type variable: it stands for one type, whichever (TYPE-08)
    if is_name(node) and any(named(node.text, t) for named in NAMED):
        return Con(node.text)
    if is_name(node) and node.text[:1].isupper() and node.text not in ('Op', 'Seq'):
        leave_open(t.facts, 'library', f'Typ {node.text} in Zeile {node.line}')    # NM: whether the library brings it
        return ANY
    if is_call(node) and is_name(node.items[0]):
        head, args = node.items[0].text, node.items[1:]
        if head in ('List', 'Events') and len(args) == 1:
            return Con(head, (type_from(args[0], t, rigid),))
        if head == 'List':
            t.report('E-TYP-03', node.line, f'der Typ einer Liste trägt weder Größe noch Grenze: {text_of(node)}; Vorschlag: bounded')
            return ANY
        if head == 'Fn' and len(args) == 2 and isinstance(args[0], Seq) and args[0].open == '[':
            return fn_type([type_from(a, t, rigid) for a in args[0].items], type_from(args[1], t, rigid))
        if head[:1].isupper() and head not in ('Op', 'Seq', 'Fn', *KNOWN) and not any(named(head, t) for named in NAMED):
            leave_open(t.facts, 'library', f'Typ {text_of(node)} in Zeile {node.line}')    # a size only there (TYPE-14)
            return ANY
    t.report('E-TYP-03', node.line, f'{text_of(node)} ist kein Typ')
    return ANY


def substituted(typ, fresh):
    """The type with each type variable replaced by what fresh gives for it."""
    typ = resolved(typ)
    if isinstance(typ, Con) and typ.name in fresh and not typ.args:
        return fresh[typ.name]
    if isinstance(typ, Con) and typ.args:
        return Con(typ.name, tuple(substituted(a, fresh) for a in typ.args))
    return typ


@dataclass
class Signature:
    """What a defop or a method takes and gives."""
    name: str
    positional: list          # the types of the positional parameters
    named: dict               # keyword -> (type, the default as written, or None)
    result: object
    rigid: dict               # the type variables by name
    where: list = field(default_factory=list)    # (interface, name of a type variable) from :where (IFACE-03)


WHERE = []                # functions(interface, type, call, typing) that check what :where asks of a type at a call (chapter 59)


def instantiate(sig, node, t):
    """Fresh types for the type variables at one use (Z4); a type variable never stands for a function (E-FUNKTION-03).
    The run reads them again at the place of the use (59-interfaces)."""
    fresh = t.facts.notes.setdefault('instantiated', {})[node.path] = {name: t.var(node.line) for name in sig.rigid}
    for name, v in fresh.items():
        def check(v=v, name=name):
            whole = seen(v, t)
            if isinstance(whole, Var):
                return False
            if whole.name == 'Fn':
                t.report('E-FUNKTION-03', node.line, f'die Typvariable {name} von {sig.name} steht für eine Funktion')
            return True
        t.soon(check)
    for interface, name in sig.where:
        for need in WHERE:
            need(interface, fresh[name], node, t)
    return fresh


def call_with(sig, node, t):
    """A call of a defop: positional arguments first and complete, then named ones (K1 Regel 2); what does not fit
    the parameters is E-AUFRUF-01 (N10, N11), a missing named parameter takes its default (N6)."""
    fresh = instantiate(sig, node, t)
    args, n = node.items[1:], len(sig.positional)
    for a, p in zip(args, sig.positional):
        t.expect(substituted(p, fresh), type_of(a, t), a.line, f'ein Argument von {sig.name}')
    if len(args) < n:
        t.report('E-AUFRUF-01', node.line, f'{sig.name} hat {n} positionelle Parameter')
    rest, given = list(args[n:]), []
    while rest:
        word = rest[0]
        if not is_keyword(word) or word.text not in sig.named or word.text in given or len(rest) < 2:
            t.report('E-AUFRUF-01', word.line, f'{text_of(word)} passt nicht zu den Parametern von {sig.name}')
            break
        given.append(word.text)
        t.expect(substituted(sig.named[word.text][0], fresh), type_of(rest[1], t), rest[1].line, f'{word.text} von {sig.name}')
        rest = rest[2:]
    for word, (typ, default) in sig.named.items():
        if default is None and word not in given:
            t.report('E-AUFRUF-01', node.line, f'{sig.name} braucht {word}')
    return substituted(sig.result, fresh)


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
            sig = t.signatures[b] = signature_of(node, t)
            t.schemes[b] = lambda use, sig=sig: as_value(sig, use, t)
            t.callers[b] = lambda call, t, sig=sig: call_with(sig, call, t)


def as_value(sig, node, t):
    """The bare name of a defop: a function of its positional parameters; with a named parameter that has no default,
    it fits no function type (Z1.13)."""
    missing = [word for word, (typ, value) in sig.named.items() if value is None]
    if missing:
        t.report('E-TYP-09', node.line, f'{sig.name} passt an keinen Funktionstyp: {missing[0]} hat keine Vorgabe')
        return ANY
    return substituted(fn_type(sig.positional, sig.result), instantiate(sig, node, t))


def define_defops(t):
    """The body of a defop with its parameters and its result typed as its signature says (TYPE-05)."""
    for node, b in t.facts.notes.get('defops', []):
        if b in t.signatures:
            sig, params = t.signatures[b], defop_parts(node)[1]
            positional, named = param_parts(params)
            for p, typ in zip(positional, sig.positional):
                t.own[t.binding(node.path, params.index(p))] = typ
            for word, p in named:
                t.own[t.binding(node.path, params.index(p))] = sig.named[word.text][0]
                if len(p.items) == 4:
                    default(p.items[3], sig.named[word.text][0], t)
            body = split_options(defop_parts(node)[3])[1]
            t.expect(sig.result, body_type(body, t), body[-1].line, f'das Ergebnis von {sig.name}')


def default(value, typ, t):
    """A default is a literal or a function value (P2); what else it may be, NR-87 asks."""
    if not (is_number(value) or is_bool(value) or is_string(value) or is_keyword(value) or is_call(value) and value.items[0].text == 'fn'):
        leave_open(t.facts, 'NR-87', f'der Vorgabewert {text_of(value)} in Zeile {value.line}')
    t.expect(typ, type_of(value, t), value.line, 'der Vorgabewert')


DECLARE.append(declare_defops)
DEFINE.append(define_defops)


@typer('|>')
def type_pipe(node, t):
    """|> has the type of the call it stands for (DEFOP-31)."""
    whole = next((w for n, w in t.facts.notes.get('pipes', []) if n is node), None)
    return ANY if whole is None else type_of(whole, t)       # E-FORM-03 (DEFOP-31, DEFOP-32)


@functools.lru_cache(maxsize=32)
def types_in(trees):
    """For the run: the type of each expression, by its place, as show_type writes it."""
    t = typing(gather(trees))
    return {path: show_type(typ) for path, typ in t.types.items()}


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

![[NR-39]]

## Wo ein Typ erwartet wird

![[TYPE-05]]

![[NR-45]]

## Löcher

![[TYPE-06]]

![[TYPE-07]]

Ein Name, dessen Ausdruck so einen Typ hat, gibt ihn an jedem Gebrauch; gebraucht ist er trotzdem, und ein `fn` in seinem Ausdruck ist keiner, den niemand benutzt ([[FN-08]]). `(sum (fn [y] 1))` und `(let [n (sum (fn [y] 1))] n)` bekommen dieselben Befunde ([[ZS-22]]):

```fuga finding=E-TYP-01@1,E-TYP-07@1
(let [n (sum (fn [y] 1))] n)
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
