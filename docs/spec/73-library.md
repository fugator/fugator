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

Ein Name dieses Kapitels ist ein Name wie jeder andere: Bindet ein `let` oder ein Parameter ihn, ist der Aufruf der Aufruf ihres Werts ([[LET-08]]). Sonst liest das Modell, was unter ihm steht, wie unter einem Operator. Nimmt er eine andere Zahl von Argumenten, als seine Regel sagt, ist es `E-AUFRUF-01` ([[DEFOP-34]]). Über einem Raster kennt die Namen dieses Kapitels, die keine Operatoren aus [[20-expressions]] sind, nur die Bibliothek; dort hält das Modell an.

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
    depends on a hole, on what only the library knows or on a raster: over a raster only the library knows the names
    of this chapter."""
    args = [type_of(a, t) for a in node.items[1:]]
    if not right_number(args, least, most):
        t.miscalled(node, f'{head} mit {len(args)} Argumenten')
        return None
    if any(is_raster(seen(a, t)) for a in args):
        leave_open(t.facts, 'library', f'{head} über einem Raster in Zeile {node.line}')
    return None if any(seen(a, t) == ANY for a in args) else args


def library_placed(head, node, t, least, most, wanted):
    """The type of a call of a name of the library whose arguments have the types wanted, in their order; beside a hole
    or a raster too, where library_types reads the call no further. It is what the name says of itself (always)."""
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


OF_THE_PACKAGE = set()    # the names of ADR-0088 that library_values computes, in this chapter and in 74-time


WANTED = {}               # the types of the arguments of a name, in their order, where arrived asks for them


def arrived(head, node, values):
    """The values of the arguments of a call. The checker does not know the type of p, of its fields and of a value on
    the GPU; where one of them is not of the type this name wants, the model stops (box raster-signatures in 67-rasters)."""
    for value, wanted in zip(values, WANTED.get(head, ())):
        if kind(value) != wanted.name:
            not_modelled('raster-signatures', f'{head} mit {show_value(value)} in Zeile {node.line}')
    return values


def library_values(head, node, env, run):
    """The values of the arguments of a call of a name of the library. A raster the checker sees does not come here:
    it stops at it (library_types), and one of another island stops earlier (box island-rasters in 67-rasters). A value
    on the GPU is a raster with no dimension of the type of its texel (66-gpu), and the checker does not see it; where
    one comes to a name of ADR-0088, the model stops, as over a raster."""
    values = [evaluate(a, env, run) for a in node.items[1:]]
    if head in OF_THE_PACKAGE and any(isinstance(v, Raster) and not v.size for v in values):
        not_modelled('library', f'{head} über einem Wert auf der GPU in Zeile {node.line}')
    values = arrived(head, node, values)
    return holding(values, LIST_CALLS[head], node) if head in LIST_CALLS else values


HOLDS = {'Int': is_int, 'Float': lambda v: isinstance(v, float), 'String': lambda v: isinstance(v, str),
         'Option': lambda v: isinstance(v, Case) and v.name in ('Some', 'None')}      # a type -> is this a value of it; later chapters add theirs


def holding(values, signature, node):
    """The arguments of a call, once each is a value of the type its parameter names: the type of what a port gives
    the checker does not see (box signatures in 20-expressions)."""
    def check(value, typ):
        if typ.name == 'List':
            for v in elements(value, node):
                check(v, typ.args[0])
        elif not HOLDS.get(typ.name, lambda v: True)(value):
            not_modelled('signatures', f'{signature.name} in Zeile {node.line} mit {show_value(value)}')
    for value, typ in zip(values, signature.positional):
        check(value, typ)
    return values


ALWAYS.update({'and': BOOL, 'or': BOOL, '>': BOOL, '<=': BOOL, '>=': BOOL, 'floor-int': INT, 'ceil-int': INT, 'round-int': INT,
               'int': INT, 'float': FLOAT, 'length': FLOAT, 'distance': FLOAT})    # what a call gives whatever its arguments are


def scan_arguments(node, scope, owner, facts):
    for item in node.items[1:]:
        scan(item, scope, owner, facts)


def library_calls(*heads):
    """Names of the library that the model reads like a call of an operator: it reads what stands under them."""
    for head in heads:
        SCANNERS[head] = scan_arguments


def any_of(head, args, node, t):
    """Has one of these arguments, now that it is known, any type? Then the checker checks no further; over a raster
    only the library knows the names of this chapter (library_types)."""
    known = [seen(a, t) for a in args]
    if any(is_raster(a) for a in known):
        leave_open(t.facts, 'library', f'{head} über einem Raster in Zeile {node.line}')
    return any(a == ANY for a in known)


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

Über einem Raster hält das Modell an diesen Namen an, auch an `min`:

```fuga clean open=library size=2x1
(min (generate (rel 1.0) (fn [p] 1.0)) (generate (rel 1.0) (fn [p] 2.0)))
```

Der Prüfer hält dort an, wo er das Raster sieht, auch wenn der Aufruf nie läuft, wie im Körper einer `fn`, die niemand aufruft:

```fuga clean open=library
(let [f (fn [] (floor (generate (vox 2 1 1) (fn [p] 0.5))))]
  1)
```

Ein Wert auf der GPU ist ein Raster ohne Dimension ([[66-gpu]]) und hat den Typ seines Texels; der Prüfer sieht ihn nicht. Über einem Raster kennen die Namen des Pakets von [[ADR-0088]], die keine Operatoren aus [[20-expressions]] sind, nur die Bibliothek, und ob sie Texel-Operatoren sind ([[RASTER-31]]), sagt kein Satz. Kommt beim Rechnen ein Wert auf der GPU an einen von ihnen, der mit ihm rechnet, in diesem Kapitel oder in [[74-time]], hält das Modell darum an, wie über einem Raster, auch im GPU-Körper; `Some` rechnet nicht mit ihm, es hält ihn nur, und `or-else` gibt ihn wieder heraus:

```fuga clean open=library
(let [q (generate (vox 2 1 1) (fn [p] 0.75))]
  (generate (vox 2 1 1) (fn [p] (max (texel q (ivec3 p.px.x 0 0)) 0.5))))
```

```fuga clean open=library
(max (mean (generate (vox 2 1 1) (fn [p] 0.5)) :else 0.0) 0.1)
```

Ebenso an `>=` und an `vec2`:

```fuga clean open=library
(>= (mean (generate (vox 2 1 1) (fn [p] 0.5)) :else 0.0) 0.5)
```

```fuga clean open=library
(let [w (vec2 (mean (generate (vox 2 1 1) (fn [p] 0.5)) :else 0.0) 1.0)]
  w.y)
```

Ebenso an `mix`, das rechnet wie `lerp` ([[LIB-29]]):

```fuga clean open=library
(mix (mean (generate (vox 2 1 1) (fn [p] 0.5)) :else 0.0) 1.0 0.5)
```

Als Gewicht von `mix` sieht der Prüfer auch ein Raster nicht; das Modell hält ebenso an:

```fuga clean open=library
(mix 0.0 1.0 (generate (vox 2 1 1) (fn [p] 0.5)))
```

Ebenso am Wert von `sample`, auch er ein Wert auf der GPU:

```fuga clean open=library size=2x1
(abs (sample (generate (rel 1.0) (fn [p] (- p.uv.x 1.5))) (vec2 0.5 0.5)))
```

```fuga clean open=library size=2x1
(max 0.0 (sample (generate (rel 1.0) (fn [p] p.uv.x)) (vec2 0.5 0.5)))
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

Auch wo der Prüfer den Typ eines Arguments erst kennt, wenn die Gebräuche eines Namens sich treffen ([[TYPE-02]]), hält das Modell über einem Raster an (`any_of`):

```fuga clean open=library size=2x1
(let [f (fn [x] (abs x))]
  (f (generate (rel 1.0) (fn [p] 1.0))))
```

Ist der Typ dann einer, den nur die Bibliothek kennt, prüft der Prüfer dort nicht weiter. Hier hält das Modell erst am Gerät an (Kasten `sources` in [[61-ports]]):

```fuga clean open=sources
(let [f (fn [x] (min (vec2 1.0 2.0) x))]
  (f (port tisch x)))
```

```fuga clean open=sources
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
    if ANY in (A, B):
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
    if any_of(head, (a, b), node, t):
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
OF_THE_PACKAGE.update({'min', 'max', 'clamp', 'abs', 'sqrt', 'floor', 'ceil', 'round', 'fract', 'floor-int', 'ceil-int',
                       'round-int', 'int', 'float'})
SCALAR = {}               # head -> what it computes from one number, or from two for min and max (LIB-14 to LIB-28)
COMPONENTWISE = {}        # name of a type of the library -> (the type of its components, how many), where the library computes per component (LIB-30, LIB-43)
PER_COMPONENT = []        # the names that compute per component (LIB-33)


def components(value):
    """The components of a vector or the channels of a color; None for any other value."""
    if isinstance(value, Vector):
        return value.components
    if isinstance(value, Color):
        return value.channels
    return None


def like(value, parts):
    """A value of the same type as value with these components."""
    return Color(tuple(parts)) if isinstance(value, Color) else Vector(tuple(parts))


def one_number(head, node, env, run):
    """The value of a call of one of these names with one argument: per component where it is a vector (LIB-33)."""
    (x,) = library_values(head, node, env, run)
    parts = components(x)
    if parts is not None and head in PER_COMPONENT:
        return like(x, [SCALAR[head](c) for c in parts])
    return SCALAR[head](a_number(x, head, node))


def type_one(head, node, t, wants):
    """A call with one argument: wants looks at the type of the argument and gives the type of the result."""
    return library_typed(head, node, t, 1, 1, lambda args: waiting_type(node, t, args, lambda: one_type(head, args[0], node, t, wants)))


def one_type(head, arg, node, t, wants):
    if any_of(head, (arg,), node, t):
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


def a_number(x, head, node):
    """x, which must be a number: p in the delegate of generate and its fields have a type the checker does not know."""
    if not isinstance(x, (int, float)):
        not_modelled('raster-signatures', f'{head} mit {show_value(x)} in Zeile {node.line}')
    return x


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

![[LIB-17]]

![[LIB-18]]

![[LIB-19]]

![[LIB-20]]

![[LIB-21]]

![[LIB-22]]

![[LIB-23]]

![[LIB-24]]

![[LIB-25]]

![[LIB-26]]

![[LIB-27]]

![[LIB-28]]

![[LIB-29]]

Den Typ von `p` im Delegate von `generate` und den seiner Felder kennt der Prüfer nicht (Kasten `raster-signatures` in [[67-rasters]]). Kommt dort beim Rechnen an einem Namen, der mit einer Zahl oder einem Vektor rechnet, etwas anderes an, hält das Modell an:

```fuga clean open=raster-signatures size=2x1
(generate (rel 1.0) (fn [p] (floor p)))
```

```fuga clean open=raster-signatures size=2x1
(generate (rel 1.0) (fn [p] (int p.uv)))
```

```fuga clean open=raster-signatures size=2x1
(generate (rel 1.0) (fn [p] (length p)))
```

```fuga clean open=raster-signatures size=2x1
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
        one_kind(head, (a, b), ())
        return like(a, [PAIR_VALUES[head](x, y) for x, y in zip(pa, pb)])
    if pa is not None:
        return like(a, [PAIR_VALUES[head](x, b) for x in pa])
    return like(b, [PAIR_VALUES[head](a, y) for y in pb])


PAIR_VALUES = {head: BASE[head] for head in BASE}
PAIR_VALUES.update({'min': lambda a, b: SCALAR['min'](a, b), 'max': lambda a, b: SCALAR['max'](a, b)})
library_calls('rgba')
OF_THE_PACKAGE.update({'rgba', 'and', 'or', '>', '<=', '>=', 'vec2', 'vec3', 'ivec2', 'ivec3', 'dot', 'length',
                       'distance', 'normalize', 'rgb'})    # LIB-04, LIB-11, LIB-31, LIB-36 to LIB-39, LIB-41


@typer('rgba')
def type_rgba(node, t):
    return library_placed('rgba', node, t, 4, 4, [FLOAT] * len(node.items))


@form('rgba')
def eval_rgba(node, env, run):
    """(rgba r g b a) multiplies r, g and b with a itself (RASTER-53)."""
    r, g, b, a = library_values('rgba', node, env, run)
    return Color(tuple(BASE['*'](c, a) for c in (r, g, b)) + (a,))
```

![[LIB-30]]

![[LIB-31]]

Wo der Prüfer an `vec2`, `vec3`, `ivec2` oder `ivec3` den Typ eines Arguments nicht kennt, zählt er nicht, ob die Komponenten reichen; passen beim Rechnen ihre Zahl oder ihre Art nicht, hält das Modell an (Kasten `raster-signatures` in [[67-rasters]]):

```fuga clean open=raster-signatures size=2x1
(generate (rel 1.0) (fn [p] (let [v (vec3 p.uv)] v.x)))
```

```fuga clean open=raster-signatures size=2x1
(generate (rel 1.0) (fn [p] (let [v (vec2 p 1.0)] v.y)))
```

```fuga clean open=raster-signatures size=2x1
(generate (rel 1.0) (fn [p] (let [v (vec3 p.px 0.5)] v.x)))
```

```fuga clean open=raster-signatures size=2x1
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

Im Delegate von `generate` kennt der Prüfer den Typ von `p` nicht (Kasten `raster-signatures` in [[67-rasters]]). Kommt dort beim Rechnen an `dot`, `length`, `distance` oder `normalize` etwas an, das kein Vektor ist, hält das Modell an (`dot` in [[LIB-36]]):

```fuga clean open=raster-signatures size=2x1
(generate (rel 1.0) (fn [p] (length (- p.uv.x 1.5))))
```

Es reicht, wenn eines der beiden Argumente kein Vektor ist, wie hier an `dot`:

```fuga clean open=raster-signatures size=2x1
(generate (rel 1.0) (fn [p] (dot p (vec2 1.0 0.0))))
```

```fuga clean open=raster-signatures size=2x1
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

Den Typ eines Werts auf der GPU kennt der Prüfer nicht. Kommt einer an `or-else` an, wo eine `Option` stehen muss, hält das Modell beim Rechnen an (Kasten `raster-signatures` in [[67-rasters]]):

```fuga clean open=raster-signatures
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
    result = call_with(LIST_CALLS[head], node, t)
    return ANY if any_of(head, [t.types[a.path] for a in node.items[1:] if a.path in t.types], node, t) else result


T, LIST_T = Con('t'), list_type(Con('t'))
TEST_T = fn_type([Con('t')], BOOL)


def some_or_none(values):
    return Case('Some', (values[0],)) if values else Case('None', ())


def kept_where(xs, p, keep, run, node):
    """The elements of xs for which p is keep, in their order."""
    return [x for x in xs if truth(call(p, [x], run, node), f'der Delegate von {node.items[0].text} in Zeile {node.line}') == keep]
```

Hat ein Argument einen Typ, den nur die Bibliothek kennt, sagt sie, was der Aufruf ergibt; der Prüfer nimmt dafür jeden Typ:

```fuga clean open=library
(+ 1 (first (smooth 1.0)))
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

`merge` ist eingebaut und in keinem Modul ([[LIB-02]]); was er tut, sagt [[EACH-33]] in [[48-for-each]]. Dazu tragen Events die Position jedes Werts in der Tick-Ordnung ([[ISLAND-08]]): die Nachricht, aus der er kommt ([[PORT-04]]), oder im Ergebnis eines `for-each` die seines Elements ([[EACH-03]]). Der Prüfer prüft nicht, dass die Argumente Events sind, und was `merge` ergibt, hat für ihn jeden Typ (Kasten `signatures` in [[20-expressions]]); was er von den Typen der Argumente weiß, muss gleich sein, sonst entscheidet die Signatur von `merge`, und die kennt das Modell nicht. Ebenso ohne Argument, über anderes als Events und über Werte verschiedener Art. Das Modell ordnet die Werte nach ihrer Position und an derselben Position nach dem Argument; zwei Werte eines Arguments stehen nie an derselben Position, denn jede Nachricht und jedes Element hat seine eigene.

```python
@scanner('merge')
def scan_merge(node, scope, owner, facts):
    for item in node.items[1:]:
        scan(item, scope, owner, facts)
    if len(node.items) == 1:
        leave_open(facts, 'signatures', f'merge ohne Argument in Zeile {node.line}')


@typer('merge')
def type_merge(node, t):
    """Whether the arguments are events the checker does not ask, and the result has any type (box signatures); two arguments whose types do not fit together stop."""
    kinds = [type_of(a, t) for a in node.items[1:]]

    def check():
        if any(not fits(a, b, t.trail) for a in kinds for b in kinds):
            leave_open(t.facts, 'signatures', f'merge in Zeile {node.line} über ' + ' und '.join(show_type(k) for k in kinds))
    t.soon(check, lambda: not any(plain(v) for k in kinds for v in open_vars(seen(k, t))))
    return ANY


@form('merge')
def eval_merge(node, env, run):
    values = [evaluate(a, env, run) for a in node.items[1:]]
    for value in values:
        if not isinstance(value, Events):
            not_modelled('signatures', f'merge in Zeile {node.line} über {show_value(value)}')
    merged = sorted(((at, v) for es in values for at, v in zip(es.at, es)), key=lambda e: e[0])    # stable: at one position the earlier argument first
    if len({kind(v) for at, v in merged}) > 1:
        not_modelled('signatures', f'merge in Zeile {node.line} über Events verschiedener Typen')
    return events_at(events_of(None), [v for at, v in merged], [at for at, v in merged])
```

## Typen mit Werten von außen

![[LIB-58]]
