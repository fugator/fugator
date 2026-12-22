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


def library_types(head, node, t, least, most):
    """The types of the arguments of a call of a name of the library that takes least to most of them (most None: as
    many as it likes). Another number is E-AUFRUF-01 (DEFOP-34). None where the call has another number, or where it
    depends on a hole, on what only the library knows or on a raster: over a raster only the library knows the names
    of this chapter."""
    args = [type_of(a, t) for a in node.items[1:]]
    if len(args) < least or most is not None and len(args) > most:
        t.report('E-AUFRUF-01', node.line, f'{head} mit {len(args)} Argumenten')
        t.give_up(*args)
        return None
    if any(is_raster(seen(a, t)) for a in args):
        leave_open(t.facts, 'library', f'{head} über einem Raster in Zeile {node.line}')
    return None if any(seen(a, t) == ANY for a in args) else args


def library_typed(head, node, t, least, most, typed):
    """The type of a call of a name of the library: typed(args) gives it from the types of the arguments; any type
    where library_types gives none."""
    args = library_types(head, node, t, least, most)
    return ANY if args is None else typed(args)


OF_THE_PACKAGE = set()    # the names of ADR-0088 that library_values computes, in this chapter and in 74-time


WANTED = {}               # the types of the arguments of a name, in their order, where arrived asks for them


def arrived(head, node, values):
    """The values of the arguments of a call. The checker does not know the type of p, of its fields and of a value on
    the GPU; where one of them is not of the type this name wants, the model stops (box raster-signatures in 67-rasters)."""
    for value, wanted in zip(values, WANTED.get(head, ())):
        if type_seen(value) != wanted.name:
            not_modelled('raster-signatures', f'{head} mit {show_value(value)} in Zeile {node.line}')
    return values


def type_seen(value):
    """The type of a value as the checker names it: a vector by its number of components and their kind."""
    parts = components(value) if isinstance(value, Vector) else None
    return kind(value) if parts is None else f"{'Vec' if {kind(x) for x in parts} == {'Float'} else 'IVec'}{len(parts)}"


def library_values(head, node, env, run):
    """The values of the arguments of a call of a name of the library. A raster the checker sees does not come here:
    it stops at it (library_types), and one of another island stops earlier (box island-rasters in 67-rasters). A value
    on the GPU is a raster with no dimension of the type of its texel (66-gpu), and the checker does not see it; where
    one comes to a name of ADR-0088, the model stops, as over a raster."""
    values = [evaluate(a, env, run) for a in node.items[1:]]
    if head in OF_THE_PACKAGE and any(isinstance(v, Raster) and not v.size for v in values):
        not_modelled('library', f'{head} über einem Wert auf der GPU in Zeile {node.line}')
    return arrived(head, node, values)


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
    for each gives a number, a vector, a colour or a time, or one of the results the program itself writes for the sign
    (84-own-signs)."""
    head = node.items[0].text
    if not any(plain(seen(a, t)) for a in args):
        return typed()
    wrong = [seen(a, t) for k, a in enumerate(args) if takes and not plain(seen(a, t)) and not takes(k, seen(a, t))]
    if wrong:
        t.give_up(*args)
        return mismatched(head, wrong[0], node, t)
    out = t.var(node.line)
    t.facts.notes.setdefault('waits', []).append((args, out))
    t.soon(lambda: t.expect(out, typed(), node.line, head), lambda: not any(plain(seen(a, t)) for a in args))

    def result():
        got = seen(out, t)
        if got != ANY and not arithmetic(got) and not any(fits(r, got, t.trail) for r in results):
            t.give_up(*args)
            t.report('E-TYP-09', node.line, f'{head} ergibt nie {show_type(got)}')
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
    return [t.signatures[b] for node, b in t.facts.notes.get('defops', [])
            if b in t.signatures and b.name.startswith(head + '(') and len(t.signatures[b].positional) == count]


def own_result(sig, node, t):
    """What such a definition gives at one call: a type variable in its result is a fresh one there (Z4)."""
    return substituted(sig.result, {name: t.var(node.line) for name in sig.rigid})


def pair_type(head, a, b, node, t):
    """The type of (head a b) for + - * / (W2): with numbers alone as chapter 20 says (NUM-05 to NUM-08); where a
    type of the library stands, as the library's table says, and what is not in it is E-TYP-09; a type nothing has fixed
    waits until it is known, for it may be a number or a type of the library. Beside a type in no row of the table it
    is wrong whatever it becomes (FN-09), and the checker says so as with numbers alone. A type of the program stands in
    the rows the program itself writes (84-own-signs)."""
    A, B = seen(a, t), seen(b, t)
    if ANY in (A, B):
        return ANY
    own = own_type(head, (a, b), node, t)
    if own is not None:
        return own
    if plain(A) or plain(B):
        own = own_signatures(head, 2, t)
        if all(plain(X) or arithmetic(X) or any(fits(sig.positional[k], X, t.trail) for sig in own) for k, X in enumerate((A, B))):
            return waiting_type(node, t, (a, b), lambda: pair_type(head, a, b, node, t), results=[own_result(sig, node, t) for sig in own])
    elif from_library(A) or from_library(B):
        return in_table(head, a, b, node, t)
    number = t.var(node.line, number=True)
    for x in (a, b):
        t.expect(number, x, node.line, head)
    return number


def in_table(head, a, b, node, t):
    if any_of(head, (a, b), node, t):
        return ANY
    for typed in TYPE_PAIRS:
        got = typed(head, a, b, node, t)
        if got is not None:
            return got
    t.report('E-TYP-09', node.line, f'{head} mit {show_type(seen(a, t))} und {show_type(seen(b, t))}')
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
    """A call with one argument: wants gives the type of the result for the type of its argument, or None where it is
    E-TYP-09."""
    return library_typed(head, node, t, 1, 1, lambda args: waiting_type(node, t, args, lambda: one_type(head, args[0], node, t, wants)))


def one_type(head, arg, node, t, wants):
    if any_of(head, (arg,), node, t):
        return ANY
    a = seen(arg, t)
    if isinstance(a, Con) and a.name in COMPONENTWISE and head in PER_COMPONENT:
        return a if wants(COMPONENTWISE[a.name][0]) is not None else mismatched(head, a, node, t)
    if from_library(a):
        return mismatched(head, a, node, t)
    got = wants(a)
    return got if got is not None else mismatched(head, a, node, t)


def mismatched(head, a, node, t):
    """An argument of a type this name does not take: E-TYP-09, and over a collection E-TYP-06 (COLL-03)."""
    t.report(mismatch(FLOAT, a, 'E-TYP-09'), node.line, f'{head} mit {show_type(a)}')
    return ANY


def a_number(x, head, node):
    """x, which must be a number: p in the delegate of generate and its fields have a type the checker does not know."""
    if not isinstance(x, (int, float)):
        not_modelled('raster-signatures', f'{head} mit {show_value(x)} in Zeile {node.line}')
    return x


def float_in(a, t, node, head):
    """The argument is a Float; a literal without a point becomes one (NUM-08)."""
    return FLOAT if t.expect(FLOAT, a, node.line, head) else ANY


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
    args = library_types('rgba', node, t, 4, 4)
    for a in args or ():
        t.expect(FLOAT, a, node.line, 'rgba')
    return COLOR if args is not None else ANY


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
