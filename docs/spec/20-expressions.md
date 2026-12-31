---
type: chapter
title: "Ausdrücke und der Tick"
status: draft
date: 2026-12-04
needs:
  - "[[00-foundations]]"
  - "[[10-reading]]"
---
# Ausdrücke und der Tick

Das Gerüst, in das die Kapitel der einzelnen Formen sich einhängen: wie der Prüfer durch den Baum geht und wie ein Tick einen Ausdruck auswertet. Die Formen selbst stehen in ihren Kapiteln.

## Was der Prüfer sammelt

Der Prüfer geht einmal durch den Baum und schreibt auf, was die Regeln brauchen: welche Namen gebunden werden und wo ein Name benutzt wird. Jede Regel ist dann eine kleine Funktion über diesen Aufzeichnungen.

```python
from dataclasses import field, is_dataclass, replace


@dataclass(eq=False)
class Binding:
    name: str
    line: int
    place: tuple          # the path of the form that binds the name
    index: int            # position among the names of that form
    at: tuple = None      # the path of the name itself; None for what a definition of the program defines


def bound_as(name, place, index):
    """The binding of a name that stands in the program; one with a prefix is not the name behind it (MOD-24)."""
    return Binding(as_code(name), name.line, place, index, name.path)


@dataclass(eq=False)
class Use:
    name: str
    line: int
    binding: object       # the Binding the name means; None if the model does not know the name
    how: str              # 'ready': bound before; 'forward': bound later in the same form;
                          # 'ambiguous': a later name of the same form and a name further out both fit;
                          # 'unseen': in a default, a parameter of its operator (DEFOP-39)
    in_prev: bool         # the name is what a prev or a readback looks back at (chapter 66)
    owner: object         # the Binding whose expression contains the use, or None
    path: tuple = ()      # where the name stands


@dataclass
class Facts:
    bindings: list = field(default_factory=list)
    uses: list = field(default_factory=list)
    malformed: list = field(default_factory=list)       # (line, text)
    undetermined: list = field(default_factory=list)    # third verdicts the walk reaches, and those a rule leaves open beside its finding
    notes: dict = field(default_factory=dict)           # what single chapters collect for their rules
    top: list = field(default_factory=list)             # the trees on the top level, as the reader gave them
    size: tuple = None                                  # the reference size of main, where the run names one (chapter 67)
    modules: object = None                              # the modules of the program, as the reader found them (chapter 70)

    def note(self, key, entry):
        self.notes.setdefault(key, []).append(entry)


def leave_open(facts, question, what):
    facts.undetermined.append(f'{question}: {what}')


class place:
    """with place(facts): one of the places a rule looks at. Where the checker cannot say what holds there, that is a
    third verdict, and the rule goes on with the next place (FIND-02)."""

    def __init__(self, facts):
        self.facts = facts

    def __enter__(self):
        return self

    def __exit__(self, kind, stop, trace):
        if isinstance(stop, Unspecified):
            self.facts.undetermined.append(str(stop))
        return isinstance(stop, Unspecified)


def apart(node, parts, scope, owner, facts, own=()):
    """A form that is not written as it must be: the checker looks at these parts of it, each for itself (FIND-09,
    FIND-10), and the form is like a hole (FIND-12). What stands in it elsewhere may fix the type of a name (FIND-04), but
    not of one with a name the form gives itself (own)."""
    facts.notes.setdefault('apart', {})[node.path] = parts
    for part in parts:
        scan(part, scope, owner, facts)
    leaves = [n for n in atoms(node) if unchecked(n, facts)]
    under = [resolve(n, scope, None).binding for n in leaves if (is_name(n) or begins_with_name(n)) and n.text.split('.')[0] not in own]
    facts.notes.setdefault('under-unknown', []).extend(b for b in under if b is not None)
    if any(is_blank(n) for n in leaves):
        under_a_hole(node, scope, facts)


def unchecked(node, facts, itself=True):
    """Is this a form the checker does not know or that is not written as it must be (itself), or does it stand in one
    where the checker does not look (FIND-02, FIND-10)?"""
    return any(node.path[:len(form)] == form and (itself or form != node.path) and not any(node.path[:len(p.path)] == p.path for p in parts)
               for form, parts in facts.notes.get('apart', {}).items())


def unread(node, scope, facts, question=None, what=None):
    """A form the model does not know: it reads nothing under it, and the form is like a hole (FIND-03). Without a
    question, a rule or a box says why."""
    if question is not None:
        leave_open(facts, question, what)
    apart(node, (), scope, None, facts)


NO_CALLS = []             # functions(form) -> the places in a form, counted from it, of brackets that are no call, whatever their first word is (chapter 70)


def definitions(trees, *heads, no_calls=frozenset()):
    """Each form with one of these heads that names something, in the order of the text, also one that is not written as
    it must be or does not stand on the top level: its name is taken all the same (FIND-11)."""
    for i, tree in enumerate(trees):
        if not isinstance(tree, Seq):
            continue
        if is_call(tree) and tree.items[0].text in heads and len(tree.items) > 1 and is_name(tree.items[1]) and (i,) not in no_calls:
            yield tree
        inner = {p[1:] for p in no_calls if p[:1] == (i,)} | {p for places in NO_CALLS for p in places(tree)}
        yield from definitions(tree.items, *heads, no_calls=inner)


def nameless(node, scope, facts):
    """A definition the checker does not look at: whatever its name means is like a hole (FIND-12)."""
    own = {node.items[1].text} if len(node.items) > 1 and is_name(node.items[1]) else set()
    facts.notes.setdefault('like-holes', set()).update(own)
    given = [e for v in node.items if isinstance(v, Seq) for e in (v.items if v.open == '[' else () if node.items[0].text == 'defop' else [v])]
    apart(node, (), scope, None, facts, own | {text_of(next(atoms(e), e)) for e in given})     # and its parameters, its fields


def atoms(node):
    """The leaves of a tree, in the order of the text."""
    if isinstance(node, Atom):
        yield node
    for item in getattr(node, 'items', ()):
        yield from atoms(item)


def with_hole(node):
    """Does a hole stand in this part of a declaration, as holes_beside finds it? Then nothing in it is wrong yet (kern 2 Nr. 13)."""
    return any(holes_beside([node], ()))
```

Spätere Kapitel hängen sich an sechs Stellen ein: wie ein Name gefunden wird (`LOOKUPS`), in welchem Aufruf eines Namens, den nichts bindet und der keine Kernform nennt, der Prüfer nichts liest (`WAITING`, [[70-modules]]), was die oberste Ebene um jeden Baum legt (`AROUND`), was sich den ganzen Gang ansieht, wenn er fertig ist (`AFTER`), welche Klammer ohne Kopf ein Wert ist (`BRACKETS`, [[64-collections]]) und was der Prüfer an jedem Aufruf eines Operators ableitet, den das Programm definiert (`DERIVED`): ob der Operator Zustand hat und ob er an der Stelle des Aufrufs liest, jeweils mit dem Weg dorthin ([[DEFOP-19]], [[DEFOP-17]]). Die Regeln über Startwert und `fn` stehen in früheren Kapiteln als die Operatoren und fragen deshalb hier.

```python
import functools


LOOKUPS = []              # functions(name, scope, in_prev) -> (binding, how) or None
WAITING = []              # functions(name, scope) -> True if nothing is read under a call of the name, where nothing binds it and it names no core form (chapter 70)
AROUND = []               # functions(trees) -> frames the top level puts around every tree (chapter 52)
AFTER = []                # functions(facts) that look at the whole walk once it is done (chapter 52)
DERIVED = []              # functions(facts) -> (call, way to a cell, way to what it reads at the call) for each call of an operator the program defines; a way is a text, None where there is none (chapter 52)
BRACKETS = {}             # opening bracket -> (scanner, evaluator) of a bracket without a head that is a value (chapter 64)
CORE_FORMS = ('module', 'use', 'defop', 'defrecord', 'defenum', 'definterface', 'instance', 'defisland',
              'fn', 'let', 'if', 'match', 'for-each', 'prev', 'reset-when', 'every-when', 'catch',    # kern 1.1
              'sequence', 'states')                                                                   # STEP-01, STATES-01


TYPINGS = []              # functions(facts) -> the findings of the types of the program (chapter 54)


def typed_findings(facts, code):
    """The findings with this code that the checker of the types gives (54-types)."""
    return [f for findings in TYPINGS for f in findings(facts) if f.code == code]


def derived(facts):
    """(call, way to a cell, way to what it reads) for each call of an operator the program defines."""
    return [entry for derive in DERIVED for entry in derive(facts)]


def scan(node, scope, owner, facts):
    """Walk one expression; forms note names their own way."""
    if is_name(node) or begins_with_name(node):          # a field path refers to the name before its first point (LET-07)
        facts.uses.append(resolve(node, scope, owner))
    elif is_field_path(node):                            # one with no name before its first point, such as .5
        leave_open(facts, 'values', f'Feldpfad {node.text} in Zeile {node.line}')
    elif is_call(node) and (is_name(node.items[0]) or is_field_path(node.items[0])):
        text = node.items[0].text
        head = resolve(node.items[0], scope, owner)           # the head of a call is a name like any other
        if len(node.path) == 1 and is_declaration(node) and (head.binding is not None or a_library_value(node)):
            return unread(node, scope, facts)            # a declaration the model does not know: REC-15 says so, of the name of a defop DEFOP-12
        if text not in CORE_FORMS and head.binding is None and any(waits(head.name, scope) for waits in WAITING):
            return unread(node, scope, facts)            # a rule or a box says why
        if text in CORE_FORMS or (text in SCANNERS and head.binding is None):
            facts.note('forms', node)
            SCANNERS[text](node, scope, owner, facts)    # a core form always; any other form only where no binding hides it
            return
        if text not in OPERATORS and (head.binding is None or head.name != text):
            return unread(node, scope, facts, 'library', f'Operator {text} in Zeile {node.line}')
        facts.uses.append(head)
        facts.note('called', head)
        facts.note('calls', (node, head))
        for item in node.items[1:]:
            scan(item, scope, owner, facts)
    elif is_number(node):
        pass                                             # its type is known later (54-types)
    elif is_blank(node):
        facts.note('holes', node)
        under_a_hole(node, scope, facts)
    elif is_call(node) and is_blank(node.items[0]):      # an operator that is not chosen yet: its arguments compute (HOLE-03)
        facts.note('holes', node.items[0])
        under_a_hole(node, scope, facts)
        for item in node.items[1:]:
            scan(item, scope, owner, facts)
    elif begins_with_digit(node) or begins_with_other_digit(node) or begins_with_other_minus(node):
        leaf_no_number(node, facts)
    elif isinstance(node, Seq) and node.open in BRACKETS:
        BRACKETS[node.open][0](node, scope, owner, facts)
    elif isinstance(node, Seq):
        unread(node, scope, facts, 'values', f'Klammer {node.open} in Zeile {node.line}')


BOTH = []                 # functions(node): is this, whose head is a name of LIBRARY_VALUES, a declaration of the library all the same (870-models)
LIBRARY_VALUES = []       # the names with a capital letter first that give a value of the library, not a declaration it knows: its cases (chapter 54), its records (chapter 56) and what a program writes into a file (FILE-88)
LEAVES = {}               # name of a type of the library -> function(text): the value a leaf writes that begins with a digit and is no number, such as 18:30, or None (74-time)


def a_library_value(node):
    return any(node.items[0].text in names for names in LIBRARY_VALUES) and not any(declares(node) for declares in BOTH)


def leaf_written(node):
    """(the name of its type, its value) of such a leaf; None for any other node."""
    values = [(name, read(node.text)) for name, read in LEAVES.items()] if isinstance(node, Atom) else []
    return next((found for found in values if found[1] is not None), None)


LEAVES_READ = []          # the kinds of declarations whose chapter reads each such leaf that it knows itself (95-timeline)


def leaf_no_number(node, facts):
    """A leaf that begins with a digit and is no number (READ-20, READ-21, READ-23): a time of day or a day is a value; in a
    declaration, what it reads there only the library knows; anywhere else it is E-BLATT-01."""
    if leaf_written(node) is not None:
        return
    if is_declaration(facts.top[node.path[0]]) and facts.top[node.path[0]].items[0].text not in LEAVES_READ:
        leave_open(facts, 'library', f'Blatt {node.text} in der Deklaration in Zeile {node.line}')
    else:
        facts.note('leaves-no-numbers', node)


@rule('READ-20')
def leaves_no_numbers(facts):
    for node in facts.notes.get('leaves-no-numbers', []):
        yield Finding('E-BLATT-01', node.line, f'{node.text} ist weder eine Zahl noch eine Uhrzeit noch ein Tag und steht nicht, wo eine Deklaration es liest')


def begins_with_name(node):
    """A field path whose part before its first point is a name (LET-07)."""
    return (is_field_path(node) and not node.text.startswith('.')
            and is_name(Atom(node.text.split('.')[0], node.line)))


def resolve(atom, scope, owner, in_prev=False):
    """Which binding a name means; the binding forms say how (chapter 30)."""
    name = atom.text.split('.')[0]                   # of a field path, the name before its first point (LET-07)
    if isinstance(atom, Prefixed):                   # no form hides it, and one of the library no definition either (MOD-21)
        scope = () if isinstance(atom, OfLibrary) else tuple(frame for frame in scope if not frame.bindings)
    for lookup in LOOKUPS:
        found = lookup(name, scope, in_prev)
        if found is not None:
            return Use(name, atom.line, found[0], found[1], in_prev, owner, atom.path)
    return Use(name, atom.line, None, 'ready', in_prev, owner, atom.path)


def under_a_hole(hole, scope, facts):
    """An expression in a hole here may fix the type of every name it can use, but not of one in whose value the hole
    stands (TYPE-35)."""
    around = [b for frame in facts.notes.get('lets', []) for b in frame.bindings if lies_in(hole.path, b.place + (1, 2 * b.index + 1))]
    facts.notes.setdefault('beside-holes', []).extend(b for b in in_sight(scope) if b not in around)


def in_sight(scope):
    """The bindings an expression in this scope can use, with a prev also one that comes later in the same form."""
    names = dict.fromkeys(b.name for frame in scope for b in frame.bindings)
    return [next(filter(None, (lookup(name, scope, False) for lookup in LOOKUPS)))[0] for name in names]


def scanned(trees):
    """The names of the program and their uses, before the chapters look at the whole (AFTER)."""
    facts = Facts(top=list(trees), modules=getattr(trees, 'modules', None))
    around = ()
    for top in AROUND:
        around = top(trees) + around
    facts.notes['around'] = around
    for tree in trees:
        scan(tree, around, None, facts)
    found = {id(b) for b in facts.bindings}
    for b in [b for frame in around for b in frame.defined if b.index is None]:
        if id(b) not in found:                           # of a definition where the checker does not look: its name is taken (FIND-11) and like a hole (FIND-12)
            facts.bindings.append(b)
            facts.notes.setdefault('like-holes', set()).add(b.name)
            facts.notes.setdefault('apart', {})[b.place] = ()
    return facts


def gather(trees, notes=()):
    facts = scanned(trees)
    facts.notes.update(notes)
    for after in AFTER:
        after(facts)
    return facts


@functools.lru_cache(maxsize=32)
def facts_of(trees):
    """What the checker gathers of the program, for the run."""
    return gather(trees)
```

Ein Name kann gelten, ohne dass das Programm ihn bindet: die eingebauten Operatoren und Werte, die kern 1.3 beim Namen nennt, die Fälle `Ok`, `Err`, `Some` und `None` (kern 2 Nr. 4) und die Namen der Bibliothek. Bindet ein `let` denselben Namen, verdeckt die Bindung ihn im ganzen `let` ([[LET-08]]). Einen Namen mit Vorsatz bindet nichts ([[MOD-24]]), also verdeckt ihn auch nichts, was eine Form bindet ([[MOD-21]]): Der Prüfer (`resolve`) und das Rechnen (`where_meant`) suchen ihn nur unter dem, was die Definitionen geben. Dem Baum sieht man ihn an (`Prefixed` in [[10-reading]]).

Am Kopf eines Aufrufs meint der Name einer der siebzehn Kernformen aus kern 1.1 immer die Form, denn kein Programm darf ihn binden ([[LET-10]]). Das Modell kennt sie alle. Jeder andere Kopf ist ein Name wie jeder andere, auch der Kopf einer Umschreibung wie `every` und ein eingebauter Name wie `entered?`, die das Modell als Form liest: Verdeckt ihn eine Bindung in Sicht, ist der Aufruf der Aufruf ihres Werts ([[LET-08]], [[LET-11]]).

Ein Blatt, das mit einer Ziffer beginnt und weder eine Zahl noch eine Uhrzeit noch ein Tag ist, wie `2/60`, meldet der Prüfer mit `E-BLATT-01` ([[READ-20]], [[READ-21]], [[READ-23]]). Steht es in einer Deklaration, liest sie es vielleicht; was sie dort liest, weiß erst die Bibliothek, und das Modell hält an (Kasten `library`).

![[FORM-01]]

## Werte

Dieses Kapitel kennt vier Arten von Werten: `Int`, `Float`, `Bool` und `Unit`. Wie breit `Int` ist, welches Format `Float` hat und welchen Typ ein Zahlliteral hat, sagen die Regeln unten ([[ADR-0017]]). `Unit` ist der Typ dessen, was nur wirkt ([[LET-05]]); er hat einen einzigen Wert, im Modell `UNIT`, den ein Beispiel `()` schreibt ([[62-effects]]).

```python
def digits(text):
    """The number a row of digits stands for; int() refuses rows of more than 4300 digits."""
    return functools.reduce(lambda n, d: 10 * n + int(d), text, 0)


def integer(text):
    """The value of a literal without a point."""
    return -digits(text[1:]) if text.startswith('-') else digits(text)


def exact(text):
    """The value of a literal as a fraction: (numerator >= 0, denominator, negative)."""
    whole_part, _, fraction = text.lstrip('-').partition('.')
    return digits(whole_part + fraction), 10 ** len(fraction), text.startswith('-')


def number_of(atom):
    """Without a point an Int (NUM-08), with a point a Float (NUM-09) of the nearest value (NUM-10)."""
    if '.' not in atom.text:
        return integer(atom.text)
    return rounded(*exact(atom.text))


def as_float(atom):
    """A literal without a point where a Float is expected: a Float (NUM-08) of the nearest value (NUM-10)."""
    return rounded(abs(integer(atom.text)), 1, atom.text.startswith('-'))


def is_nan(value):
    return isinstance(value, float) and value != value


def holds_nan(value):
    """Does NaN stand anywhere in the value?"""
    parts = value if isinstance(value, (tuple, list)) else vars(value).values() if is_dataclass(value) else ()
    return is_nan(value) or any(holds_nan(part) for part in parts)


def is_int(value):
    return isinstance(value, int) and not isinstance(value, bool)


def show_value(value):
    if isinstance(value, bool):
        return 'true' if value else 'false'
    if isinstance(value, str):
        return '"' + ''.join(ESCAPED.get(c, c) for c in value) + '"'
    return 'NaN' if value != value else str(value)


ESCAPED = {'"': '\\"', '\\': '\\\\', '\n': '\\n', '\r': '\\r', '\t': '\\t'}    # READ-10


def string_of(text):
    """The value of a string as it is written: the characters between its quotes, each escape as its character (READ-10)."""
    out, i = [], 1
    while i < len(text) - 1:
        if text[i] == '\\':
            i += 1
            out.append(next(c for c, e in ESCAPED.items() if e[1] == text[i]))
        else:
            out.append(text[i])
        i += 1
    return ''.join(out)


@dataclass(frozen=True)
class Keyword:
    """A keyword as a value (K1 Regel 2), such as :closed."""
    text: str

    def __repr__(self):
        return self.text


class Unit:
    """The type of what only acts (LET-05). It has one value, UNIT."""

    def __repr__(self):
        return '()'


UNIT = Unit()
```

![[NUM-01]]

![[NUM-02]]

![[NUM-08]]

![[NUM-09]]

![[NUM-10]]

![[NUM-12]]

![[NR-92]]

![[NUM-19]]

Ein `Int` und ein `Float` mischen sich nie:

![[NUM-05]]

![[NUM-06]]

![[NR-15]]

## Operatoren

Die Operatoren gehören der Bibliothek, nicht dem Kern. Damit Beispiele rechnen können, stehen hier acht Operatoren. Sie sind Gerüst und keine Regel; wie sie mit Zahlen rechnen, sagen die Regeln nach den Beispielen, wie viele Argumente sie nehmen, [[LIB-03]] und [[LIB-07]], und was sie über den Typen der Bibliothek rechnen, [[73-library]] und [[74-time]]. Mit zwei `Int` rechnen `+`, `-`, `*` und `/` und laufen um ([[NUM-03]]); `/` rundet dabei zur Null hin ([[NUM-13]]), `mod` gibt den Rest ([[NUM-14]]), und durch null ergeben beide 0 ([[NUM-15]]). Mit zwei `Float` runden `+`, `-`, `*` und `/` ([[NUM-11]]), und `=` und `<` vergleichen nach IEEE 754 ([[NUM-17]], [[NUM-18]]), auch mit NaN und Unendlich ([[NUM-22]]). Begegnen sich ein `Int` und ein `Float`, hält das Modell an ([[NUM-07]]).

```python
def arithmetic(head, operation):                       # head only names the line in OPERATORS
    """+, - and * with two numbers of one type (NUM-05): two Int wrap (NUM-03), two Float round (NUM-11)."""
    def apply(a, b):
        if is_int(a):
            return wrap(operation(a, b))
        return float_result(operation(a, b))
    return None, apply                                 # how many arguments: chapter 73 (LIB-03, LIB-07)


def divide(a, b):
    """/ like the others; for two Int toward zero (NUM-13), by zero 0 (NUM-15)."""
    if is_int(a):
        return 0 if b == 0 else wrap(toward_zero(a, b))
    if b == 0:                                          # IEEE 754: 0/0 and NaN/0 are NaN, anything else is infinite
        return math.nan if a == 0 or a != a else math.copysign(math.inf, math.copysign(1.0, a) * math.copysign(1.0, b))
    return float_result(a / b)


def remainder(a, b):
    """mod with two Int (NUM-14), by zero 0 (NUM-15)."""
    return 0 if b == 0 else rest(a, b)


OPERATORS = {             # head: (number of arguments or None where chapter 73 says it, what it computes); the checker gives each its types (54-types)
    '+': arithmetic('+', lambda a, b: a + b),
    '-': arithmetic('-', lambda a, b: a - b),
    '*': arithmetic('*', lambda a, b: a * b),
    '/': (None, divide),                               # how many arguments: chapter 73 (LIB-03)
    'mod': (2, remainder),
    '<': (2, lambda a, b: a < b),     # for two Float as IEEE 754 says (NUM-17, NUM-18)
    '=': (2, lambda a, b: a == b and not holds_nan(a)),      # Python takes a thing for equal to itself, NaN in a list too
    'not': (1, lambda a: not a),
}


def apply_operator(head, args):
    return OPERATORS[head][1](*args)
```

```fuga clean value=7,7
(+ 3 (* 2 2))
```

```fuga clean value=1
(- 3 2)
```

```fuga clean value=true
(< 1 2)
```

```fuga clean value=false
(< 2 2)
```

```fuga clean value=true
(not (= (- 5 2) 4))
```

```fuga clean value=true
(= 3 3)
```

![[NUM-07]]

![[NUM-03]]

![[NUM-04]]

![[NUM-11]]

Wie eine Division mit `Int` rundet, die nicht aufgeht, was `/` und `mod` durch null ergeben und was `=` und `<` mit zwei `Float` ergeben, sagen die folgenden Regeln. Sie beantworten drei Fragen, die [[ADR-0017]] offen ließ.

![[NUM-13]]

![[NUM-14]]

![[NUM-15]]

![[NUM-16]]

![[NUM-17]]

![[NUM-18]]

![[NUM-22]]

![[NUM-23]]

![[NUM-24]]

![[NR-24]]

![[NR-27]]

![[NR-25]]

Was `sin`, `exp` und die anderen Funktionen der Bibliothek auf der CPU ergeben, sagen die nächsten beiden:

![[NUM-20]]

![[NUM-21]]

![[NR-77]]

> [!missing] library
> Der Korpus benutzt 558 verschiedene Köpfe (`abgleich.md` Abschnitt 1). Das Modell kennt die Formen seiner Kapitel, diese acht Operatoren und die Namen, die [[73-library]], [[74-time]], [[78-math]] und [[88-failure]] bringen. Ein Programm, das etwas anderes benutzt, ist nicht bestimmt, auch wo der Name allein als Funktionswert steht. Unter einem Kopf, den das Modell nicht kennt, liest der Prüfer nichts, auch keinen Namen ([[ADR-0010]]).

```fuga clean open=library
(no-such-op 3)
```

```fuga clean open=library
(+ tempo 1)
```

Nicht bestimmt ist das Programm auch, wenn der unbekannte Kopf in einem Zweig steht, der nie läuft: Der Prüfer liest beide Zweige.

```fuga clean open=library
(if (< 1 2) 1 (no-such-op 3))
```

Was unter dem unbekannten Kopf steht, ist für den Prüfer kein Name. In den Programmen des Korpus nennt das zweite `strokes` einen Port, und `p` in `fn` ist ein Parameter. `port` kennt das Modell inzwischen ([[61-ports]]); auch dort sind `world` und `strokes` keine Namen, und weil das Programm kein `world` deklariert, meldet der Prüfer `E-PORT-03` ([[PORT-44]]):

```fuga finding=E-PORT-03@1
(let [strokes (port world strokes)]
  strokes)
```

```fuga clean open=library size=2x1
(let [p (generate (rel 1.0) (fn [p] (no-such-op p)))]
  p)
```

Der bloße Name eines Operators, den das Modell kennt, steht für einen `fn` ([[FN-05]]). An einem Namen, den es nicht kennt, hält es auch dort an; der einer Form ist ein Fehler ([[LIB-64]]):

```fuga clean open=library
(let [f no-such-op] 1)
```

Was außerhalb steht, prüft er weiter:

```fuga finding=W-ZUSTAND-03@2 open=library
(let [a 3]
  (prev (no-such-op a) 0))
```

Ein Kopf, den ein `let` bindet, ist bekannt, auch wenn er erst später gebunden wird:

```fuga finding=E-NAME-01@1
(let [a (b 1)
      b 2]
  a)
```

Das gilt auch, wo der Kopf ein Name der Bibliothek ist: Die Bindung verdeckt ihn im ganzen `let` ([[LET-08]]), und `(let [a (smooth 1) smooth (fn [x] x)] a)` bekommt E-NAME-01.

Ob ein unbekannter Kopf sein Argument braucht, weiß das Modell nicht. Ein Kreis durch ihn ist deshalb nicht bestimmt:

```fuga clean open=library
(let [a (foo a)]
  a)
```

Ein Feldpfad am Kopf ist kein Name, den ein `let` bindet, auch wenn sein erster Teil gebunden ist:

```fuga clean open=library
(let [p 1
      a (p.f a)]
  a)
```

Ebenso, wenn den ersten Teil ein Parameter eines `fn` bindet ([[ADR-0010]], Satz 2):

```fuga clean open=library
(let [f (fn [p] (p.x 1))]
  (f 2))
```

## Was die Typen an den Operatoren sagen

Welchen Typ ein Ausdruck hat, bestimmt der Prüfer in [[54-types]], bevor gerechnet wird; wo ein Wert nicht den Typ hat, der an seiner Stelle erwartet wird, ist es `E-TYP-09` ([[TYPE-04]]), an einer Zelle `E-TYP-05` ([[PREV-12]]). Wie viele Argumente die Operatoren nehmen, sagen [[LIB-03]] und [[LIB-07]]; eine andere Zahl ist `E-AUFRUF-01` ([[DEFOP-34]]):

```fuga finding=E-AUFRUF-01@1
(+ 1)
```

```fuga clean value=6
(+ 1 2 3)
```

```fuga finding=E-AUFRUF-01@1
(not true false)
```

`not` nimmt einen `Bool`; so gibt das Dokument zu [[ADR-0063]] das Beispiel `(if true 1 (not 3))` von [[IF-03]]:

```fuga finding=E-TYP-09@1
(not 3)
```

Wahrheitswerte sind keine Zahlen ([[NUM-05]]):

```fuga finding=E-TYP-09@1
(+ true 1)
```

```fuga finding=E-TYP-09@1
(< true 1)
```

Die Zelle von `(prev x true)` ist nach [[PREV-07]] ein `Bool`, und `x` ist an eine Zahl gebunden; an dem, was ein `prev` in seine Zelle schreibt, wird der Typ der Zelle erwartet ([[PREV-12]]):

```fuga finding=E-TYP-05@2
(let [x 1
      y (prev x true)]
  y)
```

```fuga finding=E-TYP-05@2
(let [x 0.5
      y (prev x true)]
  y)
```

Das gilt auch, wo der Wert des Programms nichts von der Zelle zeigt:

```fuga finding=E-TYP-05@2 ticks=1
(let [x 1
      y (prev x true)]
  7)
```

Der Wert eines Namens am Kopf eines Aufrufs ist eine Funktion; hier ist er ein `Int`:

```fuga finding=E-TYP-09@2
(let [+ 1]
  (+ 2 3))
```

Ein Feldpfad findet sein Feld im Typ des Werts ([[REC-04]]); ein `Int` hat keine Felder:

```fuga finding=E-TYP-11@1
(let [p 1] p.px)
```

> [!missing] signatures
> Den Typ dessen, was ein Leser von `main`, von einem Trigger oder von einem Gerät der Art `Pen` liest, und dessen, was das Drehbuch schickt, kennt der Prüfer der Typen noch nicht ([[54-types]], [[61-ports]], [[72-sources]]); dort ist ein Wert für ihn von jedem Typ. Wo ein solcher Wert nicht den Typ hat, den sein Port nennt, wo dieser Typ einen Befund oder den Typ einer Zahl ohne Punkt ändert, wo ein Port einen Funktionstyp nennt, wo ein Leser oder ein `send` nicht so geschrieben ist, wie [[61-ports]] und [[62-effects]] es lesen, oder wo Events an eine Stelle kommen, für die kein Kapitel einen Typ nennt, wie in eine Liste oder ein Paar, ist das Programm deshalb nicht bestimmt statt falsch.

> [!missing] values
> Ein Feldpfad, vor dessen erstem Punkt kein Name steht ([[LET-07]]), kommt mit dem Kapitel seiner Form, ebenso eine Klammer ohne Namen am Kopf; was in einer solchen Klammer steht, liest der Prüfer bis dahin nicht ([[ADR-0010]]). Ein Vektor ist eine Liste ([[COLL-05]]), geschweifte Klammern sind eine Map ([[DATA-09]]).

Eine Map liest der Prüfer, auch in dem Zweig, der nicht läuft:

```fuga clean value=1
(if (< 1 2) 1 (count (keys {"a" 2})))
```

```fuga finding=E-TYP-09@1
(if (< 1 2) 1 {"a" 2})
```

Eine Klammer ohne Namen am Kopf liest er ebenso wenig:

```fuga clean open=values
(1 2)
```

> [!missing] holes
> "`_` ist ein Loch, wo ein Ausdruck oder das Feld einer Deklaration stehen müsste" (`kern.md` 2 Nr. 13). Wo es als Ausdruck steht, rechnet das Modell ([[HOLE-01]] bis [[HOLE-04]]). Was in einer Deklaration gilt, der etwas fehlt, sagt `ne-abschluss.md` 6.1b G5: Fehlt eine Angabe, die nur den Host betrifft, ist das Gerät „nicht eingerichtet“ und für das Programm eines, das nicht da ist; bestimmt sie den Typ, wartet, was die Deklaration liest. Das rechnet das Modell noch nicht. Es führt das Loch als unfertig ([[HOLE-02]]), meldet dort keinen Fehler und hält an. An der Stelle eines Namens im `let` und im `fn` bindet `_` nichts ([[LET-09]]); im `defop` ebenso ([[DEFOP-36]], [[DEFOP-37]]).

```fuga clean open=holes unfinished=1
(Control c :default _)
(control c)
```

Das gilt an jeder Stelle einer Deklaration, auch in einem Eintrag, für einen Typ, in einer Liste und in einer Deklaration in ihr:

```fuga clean open=holes unfinished=1,1
(OscIn s :port _ :out [(n Float :init 0.25) _])
(port s n)
```

```fuga clean open=holes unfinished=1,1
(DmxOut b :universe 1 :in [(front _ :at 1) (nebel Float :at 2 :fallback [:hold _ (value 0.0)])])
1
```

```fuga clean open=holes unfinished=1,1,2
(Venue Foyer (Output wand :display _) (Output decke :display 2 :fallback _))
(Video film :file _)
1
```

Fehlt der Name, führt das Modell das Loch auch; anhalten muss es dort schon, weil es eine Deklaration ohne Namen nicht kennt (Kasten `library`):

```fuga clean open=library unfinished=1
(Control _ :default 0.5)
1
```

```python
def holes_in_declarations(facts):
    """Every hole in a declaration the checker reads: those in its expressions the walk found; here come those in its
    fields, its entries and its lists."""
    read = {n.path for n in facts.notes.get('forms', [])} | {n.path for n, head in facts.notes.get('calls', [])}
    for tree in facts.top:
        if is_declaration(tree) and tree.path not in facts.notes.get('apart', {}):
            parts = [n for n in tree.items[1:] if is_blank(n) or tree.items[0].text != 'Moved']    # in a Stelle a `_` is a pattern (SWAP-41)
            for node in set(holes_beside(parts, read)) - set(facts.notes.get('holes', [])):
                facts.note('holes', node)
            for node in facts.notes.get('holes', []):
                if lies_in(node.path, tree.path):
                    leave_open(facts, 'holes', f'_ in der Deklaration in Zeile {node.line}')


def holes_beside(items, read):
    """The holes among these parts and in the parts of these, where no expression stands that was read; a `_` that binds
    nothing stands only in a core form."""
    for item in items:
        if is_blank(item):
            yield item
        elif isinstance(item, Seq) and item.path not in read and not (item.items and text_of(item.items[0]) in CORE_FORMS):
            yield from holes_beside(item.items, read)


AFTER.append(holes_in_declarations)
```

> [!missing] warnings
> Meldungen zur Laufzeit (`ne-abschluss.md` 9 Nr. 3). Das Modell gibt Werte aus, aber keine Meldungen; die Warnungen nach [[NUM-04]], [[NUM-16]], [[LIB-10]], [[LIB-27]], [[TIME-08]], [[TIME-14]], [[CAM-09]], [[DRAW-11]], [[DRAW-20]], [[POSE-26]], [[ANIM-14]] und [[ANIM-15]] zeigt es nicht.

## Der Tick

Ein Tick ist eine Funktion: Aus dem Programm und dem, was die Zellen halten, werden ein Wert, die Wirkungen des Ticks in ihrer Folge und das, was die Zellen danach halten. Beobachtet werden der Wert des letzten Ausdrucks von `main`, als Blick, und die Folge der Wirkungen je Tick (P1 in [[ADR-0041]]; [[62-effects]]).

In welcher Reihenfolge ein Tick rechnet, ist nicht zu beobachten: Zellen wechseln erst am Ende (TICK-02), und die Wirkungen folgen ihrer Stelle im Text, gleich in welcher Reihenfolge gerechnet wird ([[EFFECT-14]]). Das Modell geht in Textreihenfolge und legt jede Wirkung ab, sobald es sie rechnet; so stehen sie in der Folge, die der Satz verlangt.

Zustand kann in einem Teil des Programms neu beginnen; welche Form das tut und wann, sagt ihr Kapitel (`reset-when`). Eine Zelle liegt in einem Teil, wenn ihr Ort darin liegt. Nach einem solchen Tick hält sie nur, was der Tick in sie geschrieben hat. Jeder Tick gehört einer Island: Sie gibt ihm ihren Takt und, was ihr zugestellt ist ([[61-ports]]); ohne Island ist es ein Tick von `main`, das allein läuft. Was `tick-dt` im Körper eines `every-when` ist, das in diesem Tick läuft, merkt sich der Tick für [[EVERY-07]]; das ist keine Zelle.

```python
@dataclass
class Run:
    cells: dict           # what the cells hold from earlier ticks; never changed during a tick
    fresh: dict           # what they hold once this tick has ended
    anew: list = field(default_factory=list)      # the paths of the parts whose state begins anew in this tick
    types: dict = field(default_factory=dict)     # written place of an expression -> the name of its type, as the checker found it
    effects: list = field(default_factory=list)   # (target, value, line) for each effect of this tick, in their order (EFFECT-14)
    island: object = None                         # the island that computes the tick: its clock and what it reads (61-ports)
    slower: dict = field(default_factory=dict)    # path of an every-when that runs in this tick -> tick-dt in its body (44-every-when)
    size: tuple = None                            # the reference size of the island, where the run names one (chapter 67)
    on_gpu: bool = False                          # does a GPU body compute: then a value on the GPU is its texel (chapter 67)
    calls: tuple = ()                             # the places of the instances around this one, the outermost first; more than PURE-30 allows, only those in a circle
    begun: list = field(default_factory=list)     # (prev, cell, start value) for each prev that read its start value in this tick (chapter 64)
    lost: list = field(default_factory=list)      # the errors of what stands before the last expression of a body (FAIL-04; chapter 91 asks)
    element: tuple = ()                           # the place of the element that computes (chapter 48; chapter 87 asks)


def lies_in(place, part):
    """Does the place lie in the part of the program at this path?"""
    return place[:len(part)] == part


@dataclass
class Env:
    values: dict          # name -> value, for names that have their value at this point
    places: dict          # name -> path of the form that binds it; also names that come later in the same let


DEFINED = []              # functions(trees, env) that give the names the definitions on the top level define (chapter 52)
MEANINGS = []             # functions(value, node, called, run) -> what the value of a name means at the place where it stands; called: the name is the head of a call (chapters 52, 59)
TYPED = []                # functions(trees) -> {written place: name of its type} (chapter 54)
NAMES = {}                # name -> function(node, run): the value of a name the language gives and no let binds (60-islands: tick-rate)
FIELDS = []               # functions(value, name, run) giving the field of that name of a value; None where they do not know it (chapters 56, 67)
OVER_TEXELS = [lambda args, compute, what, call, run: compute(args)]    # what a lifted call computes with (chapter 67)
ON_GPU = [lambda value: value]                               # what a value is in a GPU body (chapter 67)
READ = [lambda value, run: value]                            # hands on what is read that is the value of no form and of no name: the time zone (chapter 74), which picture of a file (chapter 87); the report sees it (chapter 71)


def types_of(trees):
    return {place: name for typed in TYPED for place, name in typed(trees).items()}
```

Ein Teil des Programms kann an mehreren Stellen rechnen: der Körper eines `defop` an jeder Stelle, die ihn aufruft ([[52-defop]]). Jede solche Instanz liegt an einem eigenen Ort, und ihre Zellen liegen in ihr. Ihr Ort ist der Ort der Stelle, dann `AT`, dann der Ort, an dem der Teil geschrieben steht. Was am geschriebenen Programm hängt und nicht an der Instanz, fragt nach dem geschriebenen Ort ([[FN-06]]). Der Weg zu einer Instanz ist ihr Ort, Aufruf für Aufruf; nur in einer Rekursion ist er länger ([[DEFOP-03]]).

```python
AT = 'at'                 # no child has this way: an instance lies at the place of its call, then AT, then its written place


def written(path):
    """The place as it is written: in an instance, what comes after the last AT."""
    return path[len(path) - path[::-1].index(AT):] if AT in path else path


class Again(str):
    """The step AT into an instance. It is the same step to everyone who asks for a place; only it knows the call it comes
    from, which does not lie in front of it where the instance computes at the place of one around it (DEFOP-03)."""


def way_to(path):
    """The way to this place in the run, from outside in: the place of every call and of every element on it, each in the
    instance it lies in, and last the place itself."""
    parts = []
    while AT in path:
        parts.append(written(path))
        step = -len(parts[-1]) - 1
        path = getattr(path[step], 'call', path[:step])
    return [path, *reversed(parts)]
```

![[TICK-01]]

![[TICK-03]]

![[TICK-04]]

![[NR-33]]

![[TICK-02]]

![[TICK-05]]

![[TICK-06]]

## Auswerten

Hat ein Ausdruck in diesem Tick keinen Wert ([[88-failure]]), rechnet der Tick ihn trotzdem, soweit es geht: Ein Aufruf braucht alle seine Argumente ([[INCR-03]]), also rechnen auch die, die hinter dem fehlenden stehen, und erst dann fehlt der Wert des Aufrufs. Eine Form, von der sonst etwas liefe, was nicht laufen darf, trägt ihr Kapitel in `OWN_NEEDS` ein.

```python
@dataclass(frozen=True)
class NoValue:
    """What stands where a name, or main, has no value in this tick: the text of the error, and whether a hole lacks (FAIL-17)."""
    text: str
    unfinished: bool

    def __str__(self):
        return '_'


HOLE = NoValue('_', True)     # what an expression a hole leaves without a value says (HOLE-01)


class Missing(Exception):
    """An expression has no value in this tick; node is the expression it was last seen in, on its way out. pure is the place
    of an instance in which nothing holds state or has an effect (chapter 53)."""

    def __init__(self, error, node=None, pure=None):
        self.error, self.node, self.pure = error, node, pure


IN_TEXT = {}              # head -> {the position, or the word before it: what} for the places of a call at which it wants a number, a text or a type written in the text (HOLE-05), or function(call) -> that
UNWRITTEN = 'unwritten'   # the run's types name each loop over a raster at which a hole stands for its number, by its place (chapter 66)
OWN_NEEDS = []            # the heads of the forms of which the parts behind one that lacks do not run; any other call needs all its arguments (INCR-03)
NEEDED = []               # functions: the facts -> (an expression with which nothing stands in where it has no value, what it is) (FAIL-43)
LACKING = []              # functions(run), told that an expression has no value in this tick (chapter 46)


def failed(text):
    """An expression fails: it has no value, and its error says this."""
    raise Missing(NoValue(text, False))


def tried(compute, *args):
    """What this computes, or the NoValue where it has no value."""
    try:
        return compute(*args)
    except Missing as missing:
        return missing.error


def all_of(values):
    """These values, all computed by now; where one is missing, the first of them says why (FAIL-19)."""
    for v in values:
        if isinstance(v, NoValue):
            raise Missing(v)
    return values


@dataclass(frozen=True)
class Unheld:
    """In a cell: a number, a vector or a colour that was never finite there (FINITE-12, FINITE-13); neutral is what stands
    for it where no start value does (FINITE-14)."""
    neutral: object


GUARD = {}                # what a cell takes where a number is not finite, and what it gives then: name -> function (98-finite)
KEEPERS = {}              # class of what a form keeps besides values -> (the values in it, itself with what a guarded cell takes of them) (98-finite)


def into_cell(new, old, run):
    """What a cell holds of a new value, with what it held, None for nothing: Unheld where that was never finite."""
    return GUARD['into'](new, old, run)


def nothing_held(held):
    """Does a cell with this in it hold nothing yet, so that it is still its first time? None is a cell that is empty."""
    return GUARD['nothing'](held)


def refilled(held, start, run):
    """What a cell holds, with the start value, which start() gives, wherever that was never finite."""
    return GUARD['refilled'](held, start, run)


def from_cell(held):
    """What a cell gives of what it holds."""
    return GUARD['from'](held)


def as_start(value):
    """What the start value of a guarded cell gives; an :init, a :default and an :else count like one (FINITE-18)."""
    return GUARD['start'](value)


def kept_in(cell, value, run):
    """The new value of a cell, and what its name gives in this tick; where it is missing, the cell keeps the old one (FAIL-07)."""
    return value if isinstance(value, NoValue) else GUARD['kept'](cell, value, run)


TYPES = '{types}'         # what the records and enums give; no word carries a curly bracket (READ-01)
HOLES = '{holes}'         # among the types of a run in which the checker computes (checked_value): the names that are like a hole


def bind_holes(run, env):
    """Where the checker computes, a name that is like a hole gives what a hole does (FIND-12). Whatever begins there with the
    definitions alone asks this."""
    for name in run.types.get(HOLES, ()):
        env.values[name], env.places[name] = HOLE, ()
    return env


def where_meant(atom, env):
    """The environment that says what this name means: behind the prefix of a module of the library that of the records and
    enums, among which those of the library stand (MOD-21)."""
    return env.values.get(TYPES, env) if isinstance(atom, OfLibrary) else env


def is_bound(atom, env):
    """Is this name, or of a field path the one before its first point, one that a form or a definition gives here?"""
    return atom.text.split('.')[0] in where_meant(atom, env).places


def form_here(node, env):
    """Is this the call of a form, which no binding hides?"""
    return is_call(node) and node.items[0].text in FORMS and (node.items[0].text in CORE_FORMS or not is_bound(node.items[0], env))


def unwritten(node):
    """{place: what} for the holes where this call wants something written in the text; the whole call is unfinished then (HOLE-05)."""
    places = IN_TEXT.get(node.items[0].text, {})
    places = places(node) if callable(places) else places
    return {item.path: places[at] for k, (before, item) in enumerate(zip(node.items, node.items[1:]), 1) for at in (k, text_of(before))
            if is_blank(item) and at in places}


def evaluate(node, env, run):
    """The value of one expression in one tick; where it has none, Missing."""
    try:
        return value_at(node, env, run)
    except Missing as missing:
        for told in LACKING:
            told(run)
        if not (missing.pure and lies_in(node.path, missing.pure)):    # there what stands behind changes nothing
            for item in behind(missing.node, node, env):
                if written(item.path) in run.types:       # an expression, no word and no name of a target
                    tried(evaluate, item, env, run)
        missing.node = node
        raise


def behind(part, node, env):
    """What stands behind the part of a call that has no value; nothing at a form of which it does not run then."""
    if not isinstance(node, Seq) or is_call(node) and node.items[0].text in OWN_NEEDS and form_here(node, env):
        return ()
    k = next((k for k, item in enumerate(node.items) if item is part), len(node.items))
    return node.items[k + 1:]


def of_a_hole(node):
    """Is this a hole, or a call with one at its head, which may give anything as well (HOLE-03)?"""
    return is_blank(node) or is_call(node) and is_blank(node.items[0])


def value_at(node, env, run):
    if is_number(node):
        if '.' in node.text:
            return number_of(node)
        whole = run.types.get(written(node.path)) != 'Float'
        return number_of(node) if whole else as_float(node)
    if is_bool(node):
        return node.text == 'true'
    if is_string(node):
        return string_of(node.text)
    if is_keyword(node):
        return Keyword(node.text)
    if leaf_written(node) is not None:
        return leaf_written(node)[1]
    if of_a_hole(node):                                  # never a value (HOLE-01, HOLE-03)
        raise Missing(HOLE, None if is_blank(node) else node.items[0])
    head = node.items[0].text if is_call(node) else ''
    if head in IN_TEXT and not is_bound(node.items[0], env) and unwritten(node) or (UNWRITTEN, written(node.path)) in run.types:    # nothing in it runs (HOLE-05)
        raise Missing(HOLE, node)
    if is_name(node) or begins_with_name(node):
        value = value_of_name(node, env, False, run)
    elif form_here(node, env):
        value = FORMS[head](node, env, run)
    elif head and is_bound(node.items[0], env):
        called = value_of_name(node.items[0], env, True, run)
        # Python counts a call of an object among its C calls, which 1000 calls inside each other exceed (PURE-59)
        value = called.__call__([tried(evaluate, a, env, run) if k in getattr(called, 'unread', ()) else evaluate(a, env, run)
                                 for k, a in enumerate(node.items[1:])], run, node)
    elif head in OPERATORS:
        value = apply_operator(head, [evaluate(a, env, run) for a in node.items[1:]])
    else:
        value = BRACKETS[node.open][1](node, env, run)
    return ON_GPU[0](value) if run.on_gpu else value


def value_of_name(node, env, called, run):
    """The value of a name, or of a field path after it, at the place where it stands."""
    name, *path = node.text.split('.')
    values = where_meant(node, env).values
    if name in values:
        value = values[name]
    else:                                                 # a name the language gives and no let binds
        assert name in NAMES, f'{name} has no value here; the checker must reject this or stop'
        value = NAMES[name](node, run)
    for meaning in MEANINGS:
        value = meaning(value, node, called, run)
    if isinstance(value, NoValue):
        raise Missing(value, node)
    for f in path:
        value = field_of(value, f, run)
    return value


def field_of(value, name, run):
    """The field of a value: what the chapter of its form says."""
    return next(f for f in (read(value, name, run) for read in FIELDS) if f is not None)


def evaluate_body(body, env, run):
    """A body is a sequence of expressions; its value is that of the last (LET-05), whatever one before it lacks (FAIL-04).
    That those before it are Unit, the checker sees to (LET-12)."""
    for e in body[:-1]:
        if isinstance(lacks := tried(evaluate, e, env, run), NoValue):
            run.lost.append(lacks)
    return evaluate(body[-1], env, run) if body else None
```

Der Kopf eines Aufrufs ist ein Name wie jeder andere: Bindet ein `let` oder ein Parameter ihn, wird sein Wert aufgerufen, auch wenn ein Operator oder eine Form des Modells so heißt, die keine Kernform ist ([[LET-10]]). Ebenso der Name, den ein `defop` definiert ([[52-defop]]). Was das Aufrufen heißt, sagt das Kapitel der Form, die den Wert liefert ([[50-fn]], [[52-defop]]); ist der Wert keine Funktion, meldet es der Prüfer vorher mit `E-TYP-09` ([[TYPE-04]]). Der Wert bekommt die Argumente, den Tick und den Aufruf selbst, denn an dessen Ort legt ein Operator seine Instanz.

Ein Name, den nichts bindet, gehört der Bibliothek, außer die Sprache gibt ihm selbst einen Wert; die Namen, deren Wert das Modell kennt, stehen in `NAMES` (`tick-rate`, [[ISLAND-30]]).

Ein Feldpfad liest die Felder des Werts, den der Name vor seinem ersten Punkt hat ([[LET-07]]), eines nach dem anderen. Welche Felder ein Wert hat, sagt das Kapitel seiner Form, für einen Record [[56-records]], für das `p` des Delegates von `generate` [[RASTER-10]]. Hat der Typ des Werts das Feld nicht, ist es ein Fehler ([[REC-04]]):

```fuga finding=E-TYP-11@1
(let [a 1] a.x)
```

Ein Körper rechnet seine Ausdrücke in ihrer Folge, und sein Wert ist der des letzten ([[LET-05]]); so rechnen ihn `let`, `fn`, `defop`, `reset-when`, `every-when`, `do`, `for-each` für jedes Element ([[EACH-02]]) und die Ausdrücke von `main` ([[TICK-06]]). Dass alle vor dem letzten den Typ `Unit` haben, prüft der Prüfer, bevor gerechnet wird ([[LET-12]]).

## Kleine Programme

Was dieses Kapitel den kleinen Programmen des Treibers beisteuert (`{}` steht für einen Ausdruck):

```small
1
0.5
true
(not {})
(+ {} {})
(< {} {})
```
