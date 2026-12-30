---
type: chapter
title: "Bibliothek, Teil 1"
status: draft
date: 2026-12-17
needs:
  - "[[63-transitions]]"
  - "[[64-collections]]"
  - "[[67-rasters]]"
  - "[[70-modules]]"
---
# Bibliothek, Teil 1

Das Kapitel bringt die Regeln des Pakets Bibliothek Teil 1 ([[ADR-0088]]): die Module der Bibliothek, die Rechenzeichen mit mehr als zwei Argumenten und `and`, `or`, `>`, `<=` und `>=`, die Operatoren auf Zahlen, Vektoren und Farben, `Option`, Operatoren auf Listen, die Umschreibung `is` und den Typ `StrokeId`. Die Zeit steht in [[74-time]]. Jeder Name, den kein Satz nennt, gehört weiter der Bibliothek, und an ihm hält das Modell an (Kasten `library` in [[20-expressions]], W4).

Ein Name dieses Kapitels ist ein Name wie jeder andere: Bindet ein `let` oder ein Parameter ihn, ist der Aufruf der Aufruf ihres Werts ([[LET-08]]). Sonst liest das Modell, was unter ihm steht, wie unter einem Operator. Nimmt er eine andere Zahl von Argumenten, als seine Regel sagt, ist es `E-AUFRUF-01` ([[DEFOP-34]]). Über Rastern rechnen seine reinen Namen Texel für Texel ([[LIB-59]]).

```python
def from_library(typ):
    """Is this a type the library gives (this chapter and 74-time)?"""
    return isinstance(typ, Con) and (typ.name in LIBRARY_TYPES or typ.name == 'Option')


def plain(typ):
    """A type nothing has fixed, of which not even that it is a number is known."""
    return isinstance(typ, Var) and not typ.number


def numeric(typ):
    return typ in (INT, FLOAT) or isinstance(typ, Var) and typ.number


def right_number(args, least, most):
    """Whether a call may have so many arguments: least to most of them; most None: as many as it likes."""
    return least <= len(args) and (most is None or len(args) <= most)


def library_types(head, node, t, least, most):
    """The types of the arguments of a call of a name of the library that takes least to most of them (most None: as
    many as it likes). Another number is E-AUFRUF-01 (DEFOP-34). None where the call has another number, or where it
    depends on a hole or on what only the library knows."""
    args = [type_of(a, t) for a in node.items[1:]]
    if not right_number(args, least, most):
        t.miscalled(node, f'{head} mit {len(args)} Argumenten')
        return None
    return None if any_of(args, t) else args


def library_placed(head, node, t, least, most, wanted):
    """The type of a call of a name of the library whose arguments have the types wanted, in their order; beside a hole
    too, where library_types reads the call no further. It is what the name says of itself (always)."""
    library_types(head, node, t, least, most)
    args = [t.types[a.path] for a in node.items[1:]]
    if right_number(args, least, most):
        for want, got, a in zip(wanted, args, node.items[1:]):
            t.expect(want, got, a, head)
    return always(head, args, t)


def not_there(args, t, takes):
    return [k for k, a in enumerate(args) if takes and seen(a, t) != ANY and not plain(seen(a, t)) and not takes(k, seen(a, t))]


def wrong_ones(args, node, t, takes):
    """The arguments that takes says the call may not have there, whatever stands beside them: each is E-TYP-09."""
    wrong = not_there(args, t, takes)
    for k in wrong:
        mismatched(node.items[0].text, seen(args[k], t), argument(node, k), t)
    return wrong


def library_typed(head, node, t, least, most, typed, takes=None):
    """The type of a call of a name of the library: typed(args) gives it from the types of the arguments; where
    library_types gives none, what the name says of itself (always). Its arguments must be known first, where takes says
    what they may be (waiting_type)."""
    args = library_types(head, node, t, least, most)
    if args is None:
        return always(head, [t.types[a.path] for a in node.items[1:]], t)
    return waiting_type(node, t, args, lambda: typed(args), takes) if takes else typed(args)


def library_values(node, env, run):
    """The values of the arguments of a call of a name of the library."""
    return [evaluate(a, env, run) for a in node.items[1:]]


ALWAYS.update({'and': BOOL, 'or': BOOL, '>': BOOL, '<=': BOOL, '>=': BOOL, 'floor-int': INT, 'ceil-int': INT, 'round-int': INT,
               'int': INT, 'float': FLOAT, 'length': FLOAT, 'distance': FLOAT})    # what a call gives whatever its arguments are


def scan_arguments(node, scope, owner, facts):
    for item in node.items[1:]:
        scan(item, scope, owner, facts)


def library_calls(*heads):
    """Names of the library that the model reads like a call of an operator: it reads what stands under them."""
    for head in heads:
        SCANNERS[head] = scan_arguments


def waiting_type(node, t, args, typed, takes=None, results=()):
    """The type of a call whose arguments must be known first: at once, or once no argument is a type nothing has fixed.
    What is wrong whatever they become is E-TYP-09 at once, also in a fn that no one uses (FN-09): an argument that
    takes(k, type) says its k-th may not have beside others, and a result of a type that none of these calls gives,
    for each takes and gives a number, a vector, a colour or a time, or one of the results the program itself writes for
    the sign (84-own-signs); an argument of another type is wrong as soon as it is known, a number only at
    once, for a literal nothing fixes becomes an Int at the end (NUM-08)."""
    head = node.items[0].text
    if not any(plain(seen(a, t)) for a in args):
        return typed()

    def refused():
        t.give_up(*args)
        return ALWAYS.get(head, ANY)                      # TYPE-30
    if wrong_ones(args, node, t, takes):
        return refused()
    out = t.var(node.line, left=WAITS)
    out.valued = not any(has_function(r) for r in results)
    t.facts.notes.setdefault('waits', []).append((args, out))

    def wrong_now():
        return any(not numeric(seen(args[k], t)) for k in not_there(args, t, takes))
    t.soon(lambda: t.becomes(refused() if wrong_now() and wrong_ones(args, node, t, takes) else typed(), out, node),
           lambda: wrong_now() or not any(plain(seen(a, t)) for a in args))

    def result():
        got = seen(out, t)
        if got != ANY and not arithmetic(got) and not any(fits(r, got, t.trail) for r in results):
            t.give_up(*args, *t.against(t.var(node.line), out, node)[1])
    t.known(out, result)
    return out


ARITHMETIC = {'Vec2', 'Vec3', 'IVec2', 'IVec3', 'Color'}    # the types of the library with rows for + - * / (LIB-33, LIB-43); 74-time adds its own


def arithmetic(typ):
    """A number, or a type of the library with rows in the table of + - * / (ARITHMETIC)."""
    return numeric(typ) or isinstance(typ, Con) and typ.name in ARITHMETIC
```

Aus der falschen Zahl folgt kein zweiter Fehler, auch wo nichts den Typ eines Arguments festlegt (`give_up` in [[54-types]]). Der Wert von `main` ist hier der `fn`, und das ist `E-FUNKTION-02` in Zeile 1 ([[FN-32]]); das folgt nicht aus dem Fehler.

```fuga finding=E-AUFRUF-01@2,E-FUNKTION-02@1
(fn [x]
  (sqrt x x))
```

Ebenso, wo ein Argument falsch ist, was ein anderes auch wird ([[FN-09]]); dann legt nichts den Typ von `y` fest, und auch das meldet der Prüfer nicht. Den Fehler `E-FUNKTION-02` in Zeile 1 gibt hier wie oben der Wert von `main` ([[FN-32]]):

```fuga finding=E-TYP-09@2,E-FUNKTION-02@1
(fn [y]
  (vec2 true y))
```

Kennt der Prüfer den Typ eines Arguments erst, wenn die Gebräuche eines Namens sich treffen ([[TYPE-02]]), und ist er dann einer, den nur die Bibliothek kennt, prüft er dort nicht weiter (`any_of`). Hier hält das Modell erst am Typ `Wolke` des Ausgangs an, den niemand definiert (Kasten `library` in [[20-expressions]]):

```fuga clean open=library
(OscIn tisch :port 9000 :out [(x Wolke :init 1)])
(let [f (fn [x] (min (vec2 1.0 2.0) x))]
  (f (port tisch x)))
```

```fuga clean open=library
(OscIn tisch :port 9000 :out [(a Wolke :init 1) (b Wolke :init 1) (c Wolke :init 1)])
(let [f (fn [x] (dot x x))
      g (fn [x] (length x))
      h (fn [x] (seconds x))]
  (+ (f (port tisch a)) (g (port tisch b)) (h (port tisch c))))
```

## Module

![[LIB-01]]

![[LIB-02]]

## Rechenzeichen

Die Rechenzeichen nehmen Zahlen wie in [[20-expressions]], dazu die Typen der Bibliothek nach ihrer Tabelle (W2): Vektoren und Farben ([[LIB-33]]) und Zeiten ([[TIME-05]]). Was nicht in ihr steht, ist `E-TYP-09`. Ein Typ, den noch nichts festlegt, wartet, bis er bekannt ist, denn neben einer Zahl kann auch ein Vektor stehen ([[LIB-34]]); legt ihn nichts fest, ist es `E-TYP-01` ([[TYPE-13]]).

```python
TYPE_PAIRS = []           # functions(head, a, b, node, typing) -> the type of (head a b) where a type of the library stands there, None where not theirs (LIB-33, 74-time)
PAIRS = []                # functions(head, a, b) -> the value of (head a b) for values of the library, None where not theirs (LIB-33, 74-time)
BASE = {head: OPERATORS[head][1] for head in ('+', '-', '*', '/')}    # what chapter 20 computes with two numbers


OWN = []                  # functions(head, args, node, typing) -> the type of a call of + - * / where an argument has a type of the program, None where none has (84-own-signs)


def own_type(head, args, node, t):
    return next((got for got in (typed(head, args, node, t) for typed in OWN) if got is not None), None)


def own_signatures(head, count, t):
    """The signatures of the definitions the program itself gives + - * / with so many parameters (84-own-signs)."""
    return [t.signatures[node.path] for node, b in t.facts.notes.get('defops', [])
            if node.path in t.signatures and b.name.startswith(head + '(') and len(t.signatures[node.path].positional) == count]


def in_a_row(head, k, typ, count, t):
    """May a value of this type be the k-th of so many arguments of + - * /, whatever stands beside it? A type nothing has
    fixed, a number, a type of the library with rows (ARITHMETIC), or one an own sign has there (84-own-signs)."""
    return plain(typ) or arithmetic(typ) or any(fits(sig.positional[k], typ, t.trail) for sig in own_signatures(head, count, t))


def own_result(sig, node, t):
    """What such a definition gives at one call: a type variable in its result is a fresh one there (Z4)."""
    return substituted(sig.result, {name: t.var(node.line) for name in sig.rigid})


def pair_type(head, a, b, node, t):
    """The type of (head a b) for + - * / (W2): with numbers alone as chapter 20 says (NUM-05 to NUM-08); where a
    type of the library stands, as the library's table says, and what is not in it is E-TYP-09; a type nothing has fixed
    waits until it is known, for it may be a number or a type of the library; beside a type in no row of the table it
    is wrong whatever it becomes (waiting_type). A type of the program stands in the rows the program itself writes
    (84-own-signs)."""
    A, B = seen(a, t), seen(b, t)
    if any_of((a, b), t):
        return ANY
    own = own_type(head, (a, b), node, t)
    if own is not None:
        return own
    if plain(A) or plain(B):
        return waiting_type(node, t, (a, b), lambda: pair_type(head, a, b, node, t), lambda k, typ: in_a_row(head, k, typ, 2, t),
                            [own_result(sig, node, t) for sig in own_signatures(head, 2, t)])
    if from_library(A) or from_library(B):
        return in_table(head, a, b, node, t)
    if not all([t.expect(t.var(node.line, number=True), x, argument(node, k), head) for k, x in enumerate((a, b))]):
        t.give_up(a, b)
        return ANY
    t.expect(a, b, argument(node, 1), head)               # two numbers of one type (NUM-05)
    return a


def beside(a, b, t):
    """What a call gives whose two arguments do not have one type: the type of the first where both are numbers (TYPE-31),
    else any type (TYPE-30)."""
    return a if numeric(seen(a, t)) and numeric(seen(b, t)) else ANY


def in_table(head, a, b, node, t):
    if any_of((a, b), t):
        return ANY
    for typed in TYPE_PAIRS:
        got = typed(head, a, b, node, t)
        if got is not None:
            return got
    if not wrong_ones((a, b), node, t, lambda k, typ: arithmetic(typ)):    # each may stand there, but not the two together: the later (TYPE-27)
        t.report('E-TYP-09', t.origin(argument(node, 1)).line, f'{head} mit {show_type(seen(a, t))} und {show_type(seen(b, t))}')
    return ANY


def paired(head, a, b):
    """The value of (head a b): for values of the library as the library computes it, otherwise as chapter 20 does."""
    for f in PAIRS:
        got = f(head, a, b)
        if got is not None:
            return got
    return BASE[head](a, b)
```

Steht neben einem Typ, den nichts festlegt, einer, der in keiner Zeile der Tabelle steht, ist der Aufruf falsch, was jener auch wird; das meldet der Prüfer auch in einem `fn`, den niemand benutzt ([[FN-09]]), wie mit Zahlen allein:

```fuga finding=E-TYP-09@1
(let [f (fn [y] (+ true y))]
  1)
```

```fuga finding=E-TYP-06@1
(let [f (fn [y] (+ y [1 2]))]
  1)
```

```fuga finding=E-TYP-09@1
(let [f (fn [y] (+ (Some 1) y))]
  1)
```

Kennt er den Typ erst, wenn die Gebräuche eines Namens sich getroffen haben, meldet er es dann:

```fuga finding=E-TYP-09@2
(let [wahr (fn [] true)
      f    (fn [y] (- y (wahr)))]
  1)
```

Den Typ von `y` legt nach diesem Fehler nichts mehr fest, und auch das ist kein zweiter ([[TYPE-20]]); `E-FUNKTION-02` gibt der Wert von `main` ([[FN-32]]):

```fuga finding=E-TYP-09@2,E-FUNKTION-02@1
(fn [y]
  (+ true y))
```

Neben einer Zahl, einem Vektor oder einer Farbe wartet er, bis er bekannt ist; legt ihn nichts fest, bleibt es in einem `fn`, den niemand benutzt, ohne Befund ([[FN-08]]):

```fuga clean value=1
(let [f (fn [y] (+ y (vec2 1.0 2.0)))]
  1)
```

```fuga clean value=1
(let [f (fn [y] (* (rgb 1.0 0.0 0.0) y))]
  1)
```

Was ein Aufruf ergibt, der so wartet, ist eine Zahl, ein Vektor, eine Farbe oder eine Zeit. Wird sein Ergebnis als etwas anderes gebraucht, ist das für jeden Typ falsch ([[FN-09]]), und aus diesem Fehler folgt kein zweiter:

```fuga finding=E-TYP-09@1
(let [f (fn [y] (not (+ 1 y)))]
  1)
```

Im zweiten Beispiel ist der `fn` der Wert von `main`, und das ist dazu `E-FUNKTION-02` in Zeile 1 ([[FN-32]]):

```fuga finding=E-TYP-09@2,E-FUNKTION-02@1
(fn [y]
  (if (abs y) 1 2))
```

```fuga clean value=3.0
(let [f (fn [y] (+ 1.0 y))
      v (f (vec2 1.0 2.0))]
  v.y)
```

Was `main` von einer Island liest, hat den Typ des Ports ([[PORT-17]]); neben einem Vektor rechnet es, wie die Tabelle sagt ([[LIB-34]]):

```fuga clean value=1.0,4.0,4.0,4.0
(defisland a :tick 60 :out [(n Float :init 0.5)] (send 2.0 -> n))
(let [v (* (port a n) (vec2 1.0 2.0))] v.y)
```

![[LIB-03]]

![[LIB-04]]

![[LIB-05]]

![[LIB-06]]

![[LIB-07]]

![[LIB-08]]

![[LIB-09]]

![[LIB-10]]

![[LIB-11]]

![[LIB-12]]

![[LIB-13]]

## Operatoren auf Zahlen

```python
library_calls('min', 'max', 'clamp', 'abs', 'sqrt', 'floor', 'ceil', 'round', 'fract', 'floor-int', 'ceil-int',
              'round-int', 'int', 'float')
SCALAR = {}               # head -> what it computes from one number, or from two for min and max (LIB-14 to LIB-28)
COMPONENTWISE = {}        # name of a type of the library -> (the type of its components, how many), where the library computes per component (LIB-30, LIB-43)
PER_COMPONENT = []        # the names that compute per component (LIB-33)


def components(value):
    """The components of a vector or of a Stereo (86-devices) or the channels of a color; None for any other value."""
    return getattr(value, 'components', getattr(value, 'channels', None))


def like(value, parts):
    """A value of the same type as value with these components."""
    return type(value)(tuple(parts))


def one_number(head, node, env, run):
    """The value of a call of one of these names with one argument: per component where it is a vector (LIB-33)."""
    (x,) = library_values(node, env, run)
    parts = components(x)
    if parts is not None and head in PER_COMPONENT:
        return like(x, [SCALAR[head](c) for c in parts])
    return SCALAR[head](x)


def type_one(head, node, t, wants):
    """A call with one argument: wants looks at the type of the argument and gives the type of the result. Only a name that
    computes per component waits for that type: any other takes one type alone, and the call fixes it (TYPE-02)."""
    def typed(args):
        return one_type(head, args[0], node, t, wants)
    return library_typed(head, node, t, 1, 1, lambda args: waiting_type(node, t, args, lambda: typed(args)) if head in PER_COMPONENT else typed(args))


def one_type(head, arg, node, t, wants):
    if any_of((arg,), t):
        return ANY
    a = seen(arg, t)
    if isinstance(a, Con) and a.name in COMPONENTWISE and head in PER_COMPONENT:
        wants(COMPONENTWISE[a.name][0])
        return a
    if from_library(a):
        return mismatched(head, a, argument(node, 0), t)
    return wants(a)


def mismatched(head, a, item, t):
    """The name of the library takes no value of this type: E-TYP-09, and over a collection E-TYP-06 (COLL-03); the item
    is the argument."""
    t.report(mismatch(FLOAT, a, 'E-TYP-09'), t.origin(item).line, f'{head} mit {show_type(a)}')
    t.give_up(a)                                          # TYPE-20
    return ALWAYS.get(head, ANY)                          # TYPE-30


def float_in(a, t, node, head):
    """The argument is a Float; a literal without a point becomes one (NUM-08)."""
    return FLOAT if t.expect(FLOAT, a, argument(node, 0), head) else ANY


def zero_with_sign(value, x):
    """An integral Float keeps the sign of x where it is zero, as on the GPU."""
    return math.copysign(value, x) if value == 0 else value
```

![[LIB-14]]

![[LIB-15]]

![[LIB-16]]

![[LIB-62]]

![[LIB-17]]

![[LIB-18]]

![[LIB-19]]

![[LIB-20]]

![[LIB-21]]

![[LIB-60]]

![[LIB-22]]

![[LIB-23]]

![[LIB-24]]

![[LIB-25]]

![[LIB-26]]

![[LIB-27]]

![[LIB-28]]

![[LIB-29]]

Der Parameter `p` im Delegate von `generate` ist keine Zahl und kein Vektor, und seine Felder sind Vektoren ([[RASTER-10]]):

```fuga finding=E-TYP-09@1 size=2x1
(generate (rel 1.0) (fn [p] (floor p)))
```

```fuga finding=E-TYP-09@1 size=2x1
(generate (rel 1.0) (fn [p] (int p.uv)))
```

```fuga finding=E-TYP-09@1 size=2x1
(generate (rel 1.0) (fn [p] (length p)))
```

```fuga finding=E-TYP-09@1 size=2x1
(generate (rel 1.0) (fn [p] (seconds (seconds p.px))))
```

## Vektoren und Farben

Ein Vektor ist im Modell ein `Vector` ([[67-rasters]]), eine Farbe eine `Color` mit vier Kanälen. Was `rgba` rechnet, sagt [[RASTER-53]].

```python
@dataclass(frozen=True)
class Color:
    """A color: its four channels r, g, b and a as it stores them, linear and premultiplied (RASTER-53)."""
    channels: tuple

    def __str__(self):
        return '(' + ' '.join(show_value(c) for c in self.channels) + ')'


def per_component(head, a, b):
    """(head a b) per component: two values of one type component by component, a number with each component."""
    pa, pb = components(a), components(b)
    if pa is not None and pb is not None:
        return like(a, [PAIR_VALUES[head](x, y) for x, y in zip(pa, pb)])
    if pa is not None:
        return like(a, [PAIR_VALUES[head](x, b) for x in pa])
    return like(b, [PAIR_VALUES[head](a, y) for y in pb])


PAIR_VALUES = {head: BASE[head] for head in BASE}
PAIR_VALUES.update({'min': lambda a, b: SCALAR['min'](a, b), 'max': lambda a, b: SCALAR['max'](a, b)})
library_calls('rgba')


@typer('rgba')
def type_rgba(node, t):
    return library_placed('rgba', node, t, 4, 4, [FLOAT] * len(node.items))


@form('rgba')
def eval_rgba(node, env, run):
    """(rgba r g b a) multiplies r, g and b with a itself (RASTER-53)."""
    r, g, b, a = library_values(node, env, run)
    return Color(tuple(BASE['*'](c, a) for c in (r, g, b)) + (a,))
```

![[LIB-30]]

![[LIB-31]]

Auch an den Feldern von `p` zählt der Prüfer, ob die Komponenten reichen; ein `IVec2` ist keine für `vec3`, ein `Vec2` keine für `ivec3`:

```fuga finding=E-AUFRUF-01@1 size=2x1
(generate (rel 1.0) (fn [p] (let [v (vec3 p.uv)] v.x)))
```

```fuga finding=E-TYP-09@1 size=2x1
(generate (rel 1.0) (fn [p] (let [v (vec2 p 1.0)] v.y)))
```

```fuga finding=E-TYP-09@1 size=2x1
(generate (rel 1.0) (fn [p] (let [v (vec3 p.px 0.5)] v.x)))
```

```fuga finding=E-TYP-09@1 size=2x1
(generate (rel 1.0) (fn [p] (let [v (ivec3 p.uv 1)] v.x)))
```

![[LIB-32]]

![[LIB-33]]

![[LIB-34]]

![[LIB-35]]

![[LIB-36]]

![[LIB-37]]

![[LIB-38]]

![[LIB-39]]

`dot`, `length`, `distance` und `normalize` nehmen Vektoren, eine Zahl und `p` selbst nicht:

```fuga finding=E-TYP-09@1 size=2x1
(generate (rel 1.0) (fn [p] (length (- p.uv.x 1.5))))
```

Es reicht, wenn eines der beiden Argumente kein Vektor ist, wie hier an `dot`:

```fuga finding=E-TYP-09@1 size=2x1
(generate (rel 1.0) (fn [p] (dot p (vec2 1.0 0.0))))
```

```fuga finding=E-TYP-09@1 size=2x1
(generate (rel 1.0) (fn [p] (dot (vec2 1.0 0.0) p)))
```

![[LIB-40]]

![[LIB-41]]

![[LIB-42]]

![[LIB-43]]

`sum` und `mean` nehmen dieselben Typen ([[COLL-71]]). Die Summe über eine leere Sammlung hat 0 in jeder Komponente ([[COLL-72]]), und `mean` teilt durch eine Zahl vom Typ der Komponenten ([[LIB-34]]):

```python
SUMMED.update({name: Color((0.0,) * 4) if name == 'Color' else Vector((SUMMED[part.name],) * n) for name, (part, n) in COMPONENTWISE.items()})
INSIDE.update({Vector: components, Color: components})
ADDED.extend(Con(name) for name in COMPONENTWISE)
```

![[NR-101]]

![[NR-102]]

## `Option`

![[LIB-44]]

![[LIB-45]]

Ein Wert auf der GPU ist keine `Option`:

```fuga finding=E-TYP-09@1
(or-else (mean (generate (vox 2 1 1) (fn [p] 0.5)) :else 0.0) 0.5)
```

## Listen

Diese Operatoren nehmen eine Liste und, wo einer steht, einen Delegate ([[FN-05]]); einen Pool nehmen sie nicht.

```python
LIST_CALLS = {}           # head -> its signature (LIB-46 to LIB-55)


def list_signature(name, params, result):
    LIST_CALLS[name] = Signature(name, params, {}, result, {'t': Con('t')})
    library_calls(name)
    TYPERS[name] = typed_list_call


def typed_list_call(node, t):
    """A call with the signature of its name; any type where an argument has any type: what the name means for a
    value whose type only the library knows, the library says (library_types)."""
    head = node.items[0].text
    result = call_with(LIST_CALLS[head], node, t, pure=True)
    return ANY if any_of([t.types[a.path] for a in node.items[1:] if a.path in t.types], t) else result


T, LIST_T = Con('t'), list_type(Con('t'))
TEST_T = fn_type([Con('t')], BOOL)


def some_or_none(values):
    return Case('Some', (values[0],)) if values else Case('None', ())


def kept_where(xs, p, keep, run, node):
    """The elements of xs for which p is keep, in their order."""
    return [x for x in xs if call(p, [x], run, node) == keep]
```

Hat ein Argument einen Typ, den nur die Bibliothek kennt, sagt sie, was der Aufruf ergibt; der Prüfer nimmt dafür jeden Typ:

```fuga clean open=library
(OscIn tisch :port 9000 :out [(x Wolke :init 1)])
(+ 1 (first (port tisch x)))
```

![[LIB-46]]

![[LIB-47]]

![[LIB-48]]

![[LIB-49]]

![[LIB-50]]

![[LIB-51]]

![[LIB-52]]

![[LIB-53]]

![[LIB-54]]

![[LIB-55]]

## `is`

![[LIB-56]]

![[LIB-57]]

## `merge`

`merge` ist eingebaut und in keinem Modul ([[LIB-02]]); was er tut, sagt [[EACH-33]] in [[48-for-each]]. Dazu tragen Events die Position jedes Werts in der Tick-Ordnung ([[ISLAND-08]]): die Nachricht, aus der er kommt ([[PORT-04]]), oder im Ergebnis eines `for-each` die seines Elements ([[EACH-03]]). Der Prüfer prüft nicht, dass die Argumente Events sind, und was `merge` ergibt, hat für ihn jeden Typ (Kasten `signatures` in [[20-expressions]]). Wo der Typ der Argumente dort etwas änderte, hält das Modell an, wie an dem, was `main` sendet ([[61-ports]]); was er von dem Typ des einen nicht weiß, sagt ihm ein anderes. Was er von den Typen der Argumente weiß, muss gleich sein, sonst entscheidet die Signatur von `merge`, und die kennt das Modell nicht. Ein Befund, den es nicht gäbe, wenn alle Argumente von einem Typ wären, hängt deshalb an ihr ([[61-ports]]). Ob `merge` neben einem `Float` einen erwartet, sagt sie auch nicht: Bleibt ein Literal ohne Punkt dort ein `Int` ([[NUM-08]]), sind es zwei Typen, auch wenn ein Loch noch einen `Float` daraus machen kann (`as_it_runs`). Ebenso ohne Argument und über anderes als Events. Das Modell ordnet die Werte nach ihrer Position und an derselben Position nach dem Argument; zwei Werte eines Arguments stehen nie an derselben Position, denn jede Nachricht und jedes Element hat seine eigene.

```python
@scanner('merge')
def scan_merge(node, scope, owner, facts):
    for item in node.items[1:]:
        scan(item, scope, owner, facts)
    if len(node.items) == 1:
        leave_open(facts, 'signatures', f'merge ohne Argument in Zeile {node.line}')


@typer('merge')
def type_merge(node, t):
    """Whether the arguments are events the checker does not ask, and the result has any type (box signatures, unseen_type
    in 61-ports); two arguments whose types do not fit together stop, also where a number without a point is an Int
    because nothing expects a Float (NUM-08): whether merge does, nobody knows."""
    kinds = [type_of(a, t) for a in node.items[1:]]

    def check():
        given = [as_it_runs(k, t) for k in kinds]
        if any(not fits(a, b, t.trail) for a in given for b in given):
            leave_open(t.facts, 'signatures', f'merge in Zeile {node.line} über ' + ' und '.join(map(show_type, given)))
    t.soon(check, lambda: not any(open_vars(seen(k, t)) for k in kinds))
    return unseen_type(('merge', node.path), lambda: of_one_type(kinds, t), False, t) if kinds else ANY


def of_one_type(kinds, t):
    """The type of the first of these, all of them being of one type, as with one signature. What the checker does not know
    of one of them another may say, but it says nothing about the others."""
    fresh = []

    def opened(typ):
        typ = resolved(typ)
        if typ == ANY:
            fresh.append(t.var(None))
            return fresh[-1]
        return typ if isinstance(typ, Var) else Con(typ.name, tuple(map(opened, typ.args)))

    first, *others = map(opened, kinds)
    t.at_end.append(lambda: t.give_up(*fresh))
    for kind in others:
        if not unify(first, kind, t.trail):
            t.give_up(first, *others)
    return first


def as_it_runs(typ, t):
    """The type, but an Int where a hole may still make a Float of a number without a point: the run has an Int (NUM-08)."""
    if resolved(typ).args:
        return Con(resolved(typ).name, tuple(as_it_runs(a, t) for a in resolved(typ).args))
    return INT if resolved(typ) == ANY and last_open(typ) in [last_open(v) for node, v in t.literals] else typ


def last_open(typ):
    """The last of the open types that stand for this one."""
    while isinstance(typ, Var) and isinstance(typ.to, Var):
        typ = typ.to
    return typ


@form('merge')
def eval_merge(node, env, run):
    values = [evaluate(a, env, run) for a in node.items[1:]]
    for value in values:
        if not isinstance(value, Events):
            not_modelled('signatures', f'merge in Zeile {node.line} über {show_value(value)}')
    merged = sorted(((at, v) for es in values for at, v in zip(es.at, es)), key=lambda e: e[0])    # stable: at one position the earlier argument first
    return events_at(events_of(None), [v for at, v in merged], [at for at, v in merged])
```

Sendet `main` ein Loch, weiß der Prüfer nicht, von welchem Typ die Events sind; dann sagt es das nächste Argument, und `(+ x 1)` nimmt kein `Bool`:

```fuga clean open=signatures unfinished=1
(send _ -> p)
(send true -> b)
(for-each [x (merge (port main p :read :all) (port main b :read :all))] (+ x 1))
```

Auch eine Zahl, die ein Loch daneben noch zu einem `Float` machen kann, passt nicht zu einem Text, und der Prüfer sagt es auch im Zweig, der nicht läuft ([[IF-03]]):

```fuga clean open=signatures unfinished=2
(let [a 1
      b (max a _)]
  (if true 0 (count (merge [a] ["x"]))))
```

Ein Literal neben Events von `Float`:

```fuga clean open=signatures ticks=2
(defisland takt :tick 60 :out [(e (Events Float))] (send 0.5 -> e))
(let [es (port takt e)]
  (merge es (for-each [x es] 1)))
```

```fuga clean open=signatures ticks=2 unfinished=4
(defisland takt :tick 60 :out [(e (Events Float))] (send 0.5 -> e))
(let [es (port takt e)
      n 1
      k _]
  (merge es (for-each [x es] n)))
```

Das gilt auch in einer Liste:

```fuga clean open=signatures ticks=2 unfinished=4
(defisland takt :tick 60 :out [(e (Events (List Float)))] (send [0.5] -> e))
(let [es (port takt e)
      n 1
      k _]
  (merge es (for-each [x es] [n])))
```

Was in einem Argument offen ist, sagt vielleicht ein anderes, hier den Typ der leeren Liste; passen sie nicht zusammen, wäre der Fehler ein anderer. In beiden Fällen hält das Modell an:

```fuga clean open=signatures
(defisland takt :tick 60 :out [(e (Events (List Int)))] (send [1] -> e))
(let [es (port takt e)]
  (merge es (for-each [x es] [])))
```

```fuga clean open=signatures
(defisland takt :tick 60 :out [(e (Events Int))] (send 1 -> e))
(let [es (port takt e)]
  (merge es (for-each [x es] [])))
```

Was der Prüfer von einem Argument nicht kennt, wie die Events, für die `main` ein Loch sendet, sagt über die anderen nichts. Hier sagt erst der Aufruf, dass `a` Events von `Bool` sind, und mit denen wäre das `+` ein Fehler:

```fuga clean open=signatures unfinished=1
(send _ -> p)
(defisland takt :tick 60 :out [(e (Events Bool))] (send true -> e))
(let [f (fn [a] (for-each [x (merge a (port main p :read :all))] (+ x 1)))]
  (f (port takt e)))
```

Auch hier legt nur, was in das Loch kommt, fest, wovon die leere Liste eine ist:

```fuga clean open=signatures unfinished=1
(send _ -> p)
(merge (port main p :read :all) (for-each [x (port main p :read :all)] []))
```

Ebenso ohne Loch: Was ein `merge` ohne Argument gibt, sagte nur seine Signatur, und die kennt das Modell nicht. Der Prüfer meldet deshalb nicht, dass nichts den Typ der leeren Liste festlegt:

```fuga clean open=signatures
(merge (merge) (for-each [x (merge)] []))
```

Von einem Stift weiß er es ([[SRC-04]]); ein `PenEvent` und ein `Bool` passen nicht zusammen, und eine leere Liste ist kein `PenEvent`:

```fuga clean open=signatures
(Pen stift)
(defisland takt :tick 60 :out [(e (Events Bool))] (send true -> e))
(merge (port takt e) (port stift pen))
```

```fuga clean open=signatures
(Pen stift)
(merge (port stift pen) (for-each [x (port stift pen)] []))
```

Ein Fehler, der mit jedem Typ einer ist, bleibt auch neben einem Loch einer ([[FIND-18]]):

```fuga finding=E-TYP-09@4 unfinished=2
(Pen stift)
(let [h _
      n (count (merge h (port stift pen)))]
  (+ n (count (for-each [x h] (+ (if x 1 2) x)))))
```

Sagt es keines, legt nichts den Typ fest ([[TYPE-13]]):

```fuga finding=E-TYP-01@3
(defisland takt :tick 60 :out [(e (Events Int))] (send 1 -> e))
(let [es (port takt e)]
  (merge (for-each [x es] []) (for-each [x es] [])))
```

Sagt ein anderer Gebrauch, dass es ein `Float` ist, sind es Events von einem Typ:

```fuga clean value=[],[0.5|1.0]
(defisland takt :tick 60 :out [(e (Events Float))] (send 0.5 -> e))
(let [es (port takt e)
      n 1
      m (merge es (for-each [x es] n))
      f (+ n 0.5)]
  m)
```

## Der bloße Name eines Operators

Der bloße Name eines Operators steht für den `fn`, der den Operator an diesem Ort aufruft (`nf-abschluss.md` Abschnitt 3 Punkt 2, [[FN-05]], [[FN-16]]). Bei einem Operator der Bibliothek schreibt der Leser diesen `fn` aus, bevor ein Prüfer den Text sieht: Aus `sin` wird `(fn [x] (sin x))`, mit einem Parameternamen, den kein Text schreiben kann. Eine Meldung nennt weiter den Namen, der dasteht, und den Parameter nach seinem Platz:

```pycon
>>> [f.text for f in typing(gather(read('[sin]'))).found.values()]
['sin gibt eine Funktion']
>>> [f.text for f in typing(gather(read('(fold [0] [3 1 2] append)'))).found.values()]
['das Argument 2 von append ist keine Sammlung']
```

Jede Regel über einen `fn` gilt damit auch für den Namen: wo er stehen darf, dass er keinen Zustand hat ([[FN-15]]), wo er liest und wann `check` darauf hinweist ([[FN-20]]).

Mit wie vielen Argumenten ein Operator aufgerufen werden darf, sagen die Regeln seines Kapitels; der Leser fragt den Prüfer, ob ein Aufruf mit so vielen Namen falsch ist, und zwar für jede Zahl bis acht. Verlangt der Ort mehr ([[LIB-63]]), fragt er auch danach.

```pycon
>>> numbers_right('sin'), numbers_right('clamp'), numbers_right('+'), numbers_right('if')
([1], [3], [2, 3, 4, 5, 6, 7, 8], [])
```

Eine Funktion hat kein Feld:

```fuga finding=E-TYP-11@1
(let [f sin.x] 1)
```

```python
IN_ITS_PLACE = {'E-REIN-01', 'E-REIN-02', 'E-GROESSE-02'}    # what a call has because of where it stands, whatever its arguments
MISCALLED = {'E-AUFRUF-01', 'E-SAMMLUNG-01', 'E-SCHLEIFE-01'}    # another number of arguments, or a word that is missing: :else of min-of, :max of iterate-until
ASKED = range(9)      # the numbers of arguments the checker is asked about: no operator of the library has to have more than eight


@functools.lru_cache(maxsize=None)
def wrong_with(name, n):
    """The codes of the errors in a call of this name with n arguments of which nothing is known; None where the model stops."""
    names = ' '.join(f'x{k}' for k in range(n))
    facts = gather(read(f'(let [f (fn [{names}] ({name} {names}))] 1)'))
    codes = {f.code for rule in RULES.values() for f in rule(facts) if is_error(f)}
    return None if facts.undetermined else codes


def may_have(name, n):
    """May a call of this name have n arguments, whatever else is wrong with it or stops the model, such as a pattern of
    format that is no text?"""
    return not MISCALLED & (wrong_with(name, n) or set())


@functools.lru_cache(maxsize=None)
def numbers_right(name):
    """With how many arguments a call of this operator of the library may be written, up to eight. None of them for a word
    that is no operator: a form, a value, a type, a case, and one that takes a word as it stands, such as port."""
    if not given(name) or name in (*KERN_FORMS, *LAST, *GIVEN) or capital(name):
        return []
    right = [n for n in ASKED if (codes := wrong_with(name, n)) is not None and codes <= IN_ITS_PLACE]
    some = [n for n in ASKED if may_have(name, n)]
    return right or (some if len(some) < len(ASKED) else [])


def wants_a_word(name):
    """Is every call of this operator of the library without a named argument wrong, such as one of history without :max?"""
    return not any(may_have(name, n) for n in ASKED)


def bare_names(facts):
    """The places where an operator of the library stands and is no head of a call: function values (kern 3 Nr. 4)."""
    heads = {id(head) for head in facts.notes.get('called', [])}
    return [u.path for u in facts.uses if u.binding is None and id(u) not in heads and is_name(node_at(facts, u.path)) and numbers_right(u.name)]


def words_alone(node):
    """The leaves under a node that stand at no head of a call."""
    if isinstance(node, Atom):
        return [node.text]
    return [w for i, item in enumerate(node.items) if i or not is_call(node) for w in words_alone(item)]


def in_places(trees, trees_at):
    """The program with these trees in the place of the nodes there."""
    def over(node):
        if node.path in trees_at:
            return trees_at[node.path]
        return node if isinstance(node, Atom) else Seq(node.open, tuple(over(item) for item in node.items), node.line, node.path)
    return written_anew(trees, [over(tree) for tree in trees])


PARAMETER = 'das Argument'


def name_written(node):
    """The bare name for which the reader wrote this fn; None for any other tree, and for a fn without parameters."""
    first = node.items[1].items[0] if len(node.items) == 3 and isinstance(node.items[1], Seq) and node.items[1].items else None
    written = isinstance(first, Atom) and first.text.startswith(PARAMETER)
    return replace(node.items[2].items[0], text=first.text.split(' ')[-1]) if written else None      # the head may be an own sign by now (84-own-signs)


AS_WRITTEN.append(name_written)


def calling(name, n):
    """The fn that calls the operator with its n arguments, at the place of its bare name. The names of its parameters say
    in a message what they are; they have a space in them, so no text writes them (READ-01)."""
    names = [f'{PARAMETER} {k + 1} von {name.text}' for k in range(n)]
    return rewriting(name, '(', 'fn', rewriting(name, '[', *names), rewriting(name, '(', name, *names))


def operators_called(trees):
    """The program with the fn that calls it in the place of each bare name of an operator of the library."""
    if not any(numbers_right(word) for tree in trees for word in words_alone(tree)):
        return trees
    facts = scanned(trees)
    bare = {path: node_at(facts, path) for path in bare_names(facts)}
    several = [name for name in bare.values() for first, *more in [numbers_right(name.text)] if more]
    wanted = numbers_wanted(trees, several)
    fns = {path: calling(name, next((n for n in wanted.get(path, ()) if may_have(name.text, n)), numbers_right(name.text)[0]))
           for path, name in bare.items() if len(wanted.get(path, ())) < 2}
    return in_places(trees, fns) if fns else trees


def fits_nowhere(node, t):
    """E-TYP-09 at the bare name of an operator of the library that wants a word: like that of a defop with a named
    parameter without a default, it fits no function type (FN-31). One that the reader left as it is may be any function
    until its uses meet (LIB-63); it has no field (E-TYP-11)."""
    name, *path = node.text.split('.')
    if wants_a_word(name):
        t.report('E-TYP-09', node.line, f'{name} passt an keinen Funktionstyp: sein Aufruf braucht ein benanntes Argument')
        return ANY
    if path and numbers_right(name):
        t.report('E-TYP-11', node.line, f'{name} ist eine Funktion und hat kein Feld {path[0]}')
        return ANY
    if numbers_right(name):
        return t.var(node.line)
    if name in (*KERN_FORMS, 'to', 'back-to') or given(name) and not capital(name):
        t.report('E-FORM-03', node.line, f'{node.text} ist kein Operator und steht nicht allein (LIB-64)')
        return ANY
    return None


def with_state(use):
    """What to say of a bare name of an operator of the library that wants a word and has state (FN-15)."""
    if wants_a_word(use.name) and all('E-REIN-01' in wrong_with(use.name, n) for n in ASKED):
        return f'der Name {use.name} steht als Funktionswert für einen Operator mit Zustand'


UNBOUND.append(fits_nowhere)
UNBOUND_STATE.append(with_state)
```

![[LIB-63]]

![[NR-248]]

![[LIB-64]]

## Records und Enums der Bibliothek

Records und Enums, die die Bibliothek gibt, schreibt ein Kapitel wie ein Programm; das Modell liest sie wie Definitionen eines Programms, ihre Namen aber gehören dem Modul der Bibliothek ([[74-time]], [[86-devices]]).

```python
def of_the_library(module, text):
    """Records and enums of a module of the library, or built in where module is None, written as a program writes them
    (LIBRARY_DEFINITIONS in 56-records)."""
    names = []
    for tree in read(text):
        LIBRARY_DEFINITIONS.append(tree)
        names.append(tree.items[1].text)
        if tree.items[0].text == 'defrecord':
            builds = {tree.items[1].text: build_record}
        else:
            builds = {c.items[0].text: build_case for c in tree.items[2:]}
        for name, build in builds.items():
            library_calls(name)
            TYPERS[name] = lambda node, t, build=build: build(node.items[0].text, node, t)
            BARE[name] = lambda node, t: bare_name(node.text, t.use_at[node.path], t, f'{node.text} steht ohne Klammern')
            names.append(name)
    (IN_NO_MODULE.extend if module is None else LIBRARY_MODULES[module].update)(names)
    LIBRARY_NAMES.extend(names)
```

## Typen mit Werten von außen

![[LIB-58]]
