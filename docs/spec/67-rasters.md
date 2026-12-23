---
type: chapter
title: "Raster"
status: draft
date: 2026-12-14
needs:
  - "[[56-records]]"
  - "[[58-match]]"
  - "[[59-interfaces]]"
  - "[[66-gpu]]"
---
# Raster

Das Kapitel bringt die Regeln des Pakets Raster und GPU ([[ADR-0058]]) zu den Rastern (kern 6.1 und 6.2, E9, E10): was ein Raster ist, wie `generate` es rechnet, was `p` trägt, wie Größen entstehen und wann zwei gleich sind, wie Texel-Operatoren über Raster geliftet werden, wie `select`, `texel` und `sample` lesen, welche Formate Texel haben, wie Aggregate über Raster rechnen und was eine Zelle mit einem Raster tut, wenn sich seine Größe ändert. Wo ein Wert liegt, was ein GPU-Körper ist und was dort nicht geht, steht in [[66-gpu]]; wie ein Raster im Modell aussieht, dort unter „Werte auf der GPU“.

## Raster als Werte

![[RASTER-01]]

![[RASTER-02]]

![[RASTER-03]]

![[RASTER-04]]

![[RASTER-05]]

![[RASTER-06]]

![[RASTER-07]]

![[RASTER-08]]

## `generate` und `p`

Die Formen dieses Kapitels haben eine feste Zahl von Argumenten und, wo sie welche haben, Angaben: `(generate größe delegate)`, `(rel k)`, `(vox x y z)`, `(pixels x y)`, `(size-of raster)`, `(select bedingung a b)`, `(texel raster lage :edge regel)` und `(sample raster lage :edge regel :filter :nearest)`; dazu die Lagen `(vec2 x y)`, `(vec3 x y z)` und `(ivec3 x y z)` ([[RASTER-12]]). Was anders geschrieben ist, sagen die Typen, und das Modell hält an. Der Prüfer merkt sich jeden dieser Aufrufe für die Regeln, und das zweite Argument von `generate` ist ein Delegate wie die Delegates der Operatoren über Sammlungen ([[FN-05]]).

```python
import itertools
import math
from dataclasses import dataclass, replace

CALLS = {'generate': (2, ()), 'rel': (1, ()), 'vox': (3, ()), 'pixels': (2, ()), 'size-of': (1, ()), 'select': (3, ()),
         'texel': (2, (':edge',)), 'sample': (2, (':edge', ':filter'))}    # head: (number of arguments, the options it takes)


def scan_raster_call(node, scope, owner, facts):
    head = node.items[0].text
    args, options = call_parts(node) or ([], {})
    if set(options) - set(CALLS[head][1]):
        return unread(node, scope, facts, 'raster-signatures', f'{head} in Zeile {node.line} mit einer Angabe, die kein Text nennt')
    if len(args) == CALLS[head][0]:
        facts.note(head, node)
    if head == 'generate' and len(args) > 1:
        facts.note('delegates', args[1].path)
    for a in node.items[1:]:
        if not is_keyword(a):
            scan(a, scope, owner, facts)


for head in CALLS:
    SCANNERS[head] = scan_raster_call


def delegate_fn(node, facts):
    """The fn written as a delegate here, or the one a let binds to the name written here; None for anything else."""
    e = bound_expression(node, facts) if is_name(node) else node
    return e if built_in(e, facts) == 'fn' and fn_parts(e) is not None else None     # built_in(None) is None


SIZES = {'Texture': Con('Größe einer Textur'), 'Volume': Con('Größe eines Volumens')}          # the types of a size and of p,
PLACES = {'Texture': Con('Stelle einer Textur'), 'Volume': Con('Stelle eines Volumens')}       # by the raster (RASTER-82, RASTER-86)


def raster_typer(*heads):
    """Register the typer of these forms; what does not fit their parameters is E-AUFRUF-01 (DEFOP-34)."""
    def register(fn):
        def typed(node, t):
            head = node.items[0].text
            if any(n.path == node.path for n in t.facts.notes.get(head, [])):
                return fn(node, t)
            t.miscalled(node, f'{head} passt nicht zu seinen Parametern')
            return each_alone([a for a in node.items[1:] if not is_keyword(a)], t)
        for head in heads:
            TYPERS[head] = typed
        return typed
    return register


def by_raster(table, got, what, node, t, item):
    """What the table has for the type of this item, a texture, a volume or the size of one, once it is known; any other
    type there is E-TYP-09."""
    out = t.var(node.line, left=WAITS)

    def check():
        whole = seen(got, t)
        name = next((k for k, size in SIZES.items() if whole == size), shape(whole))
        if name in table and (whole in SIZES.values()) == (what == A_SIZE):
            t.becomes(table[name], out, node)
            return
        if whole != ANY:
            t.report(mismatch(out, whole, 'E-TYP-09'), t.origin(item).line, f'{node.items[0].text} braucht {what}, nicht {show_type(whole)}')
        t.give_up(out)
    t.known(got, check)
    return out


A_SIZE, AN_IMAGE = 'eine Größe', 'eine Textur oder ein Volumen'


def raster_made(size, texel, node, t):
    """The type of a new raster of the size written here with texels of this type (GPU-75)."""
    t.known(texel, lambda: only_texels(texel, node, t))
    return by_raster({name: Con(name, (texel,)) for name in SIZES}, t.types[size.path], A_SIZE, node, t, size)
```

```fuga clean open=raster-signatures
(rel 1.0 2.0)
```

```fuga clean open=raster-signatures
(sample (generate (rel 1.0) (fn [p] 1.0)) 0.5 :wrap true)
```

Das zweite Argument von `generate` ist ein Delegate: Eine Wirkung darin hält das Modell an (Kasten `effect-purity` in [[62-effects]]), auch wo er kein `fn` ist, sondern ein `let`, das einen liefert; ein `send` dort ist dazu `E-GPU-12` ([[GPU-36]]):

```pycon
>>> gather(read('(let [f (fn [q] 1.0)] (generate (rel 1.0) (let [u (send 1 -> aus)] f)))')).undetermined
['effect-purity: send in Zeile 1 steht, wo keine Wirkung stehen darf']
```

Der Wert einer Angabe ist ein Ausdruck wie ein Argument, und ein Name in ihm folgt den Regeln der Namen ([[30-names]]):

```fuga finding=E-NAME-01@1
(let [r (texel (generate (vox 1 1 1) (fn [p] 7)) (ivec3 0 0 0) :edge e) e :zero] r)
```

Der Wert `p` hält die Lage seines Texels und die Größe des Rasters. Ein Feld von `p` als Ganzes, etwa `p.uv`, ist ein Vektor, ebenso, was `vec2`, `vec3`, `ivec2` und `ivec3` bauen. Vektoren sind Typen der Bibliothek wie `Color` ([[LIB-30]]): Ihre Richtungen `x`, `y` und `z` sind ihre Felder ([[LIB-32]]), und wie sie rechnen, sagt [[73-library]]. Als Lage stehen sie in `texel` und `sample`.

```python
@dataclass(frozen=True)
class Place:
    """p, what the delegate of generate gets for each texel: where the texel lies, and the size of the raster."""
    px: tuple
    size: tuple


@dataclass(frozen=True)
class Vector:
    """A vector of the library (chapter 73): a field of p as a whole, such as p.uv, or what vec2, vec3, ivec2 and ivec3 build."""
    components: tuple

    def __str__(self):
        return '(' + ' '.join(show_value(c) for c in self.components) + ')'
```

Ein Vektor gilt auch abseits einer Lage ([[73-library]]):

```fuga clean value=1.5
(let [v (+ 1.0 (vec2 0.5 0.5))]
  v.y)
```

Was `sample` über einem Raster auf der GPU liest, ist ein Wert auf der GPU ([[RASTER-49]]):

```fuga clean value=gpu[1.0] size=2x1
(let [v (vec2 0.5 0.5)]
  (sample (generate (rel 1.0) (fn [p] 1.0)) v))
```

Eine Lage aus `ivec3` hat Richtungen aus `Int` ([[LIB-31]]):

```fuga finding=E-TYP-09@1
(texel (generate (vox 1 1 1) (fn [p] 1.0)) (ivec3 0 0 0.5))
```

![[RASTER-09]]

![[RASTER-10]]

![[RASTER-11]]

![[RASTER-12]]

![[RASTER-13]]

![[RASTER-14]]

## Größen

Eine Größe ist im Modell die Zahl der Texel je Richtung. In den Beispielen steht sie wie vor einem Raster: `960x540`, ein Volumen `1x4x4`. `(size-of r)` ist die Größe des Rasters `r`.

```python
@dataclass(frozen=True)
class Size:
    """The value of (rel k), (vox x y z), (pixels x y) and (size-of r): how many texels in each direction."""
    dims: tuple

    def __str__(self):
        return 'x'.join(str(n) for n in self.dims)


@form('size-of')
def eval_size_of(node, env, run):
    r = evaluate(node.items[1], env, run)
    return Size(r.size)
```

```fuga clean open=raster-signatures
(size-of 3)
```

Wie viele Dimensionen ein Raster hat und welche Größe es hat, sieht der Prüfer am Text, wo der Text die Größe als `(rel …)`, `(vox …)` oder `(pixels …)` zeigt: an `generate` durch seine Größe, an einem Texel-Operator und an `select` durch ein Raster unter ihren Argumenten, an `size-of` durch sein Raster und durch Namen, die ein `let` bindet ([[RASTER-21]]). Anderswo, etwa an einem Raster aus einer Zelle, sieht er die Größe nicht; dort prüft die Laufzeit ([[RASTER-23]]). Einem Namen folgt er dabei nur einmal, auch in einem Kreis, den [[CYCLE-01]] meldet:

```fuga finding=E-KAUSAL-01@1 size=2x1
(let [a (generate (size-of a) (fn [p] 1.0))] (+ a 1.0))
```

```python
def size_source(node, facts, seen=()):
    """The (rel …), (vox …) or (pixels …) that a size or the size of a raster is, as far as the text shows it; None
    where it does not."""
    if node.path in seen:
        return None
    seen += (node.path,)
    if is_name(node):
        e = bound_expression(node, facts)
        return None if e is None else size_source(e, facts, seen)
    head = built_in(node, facts)
    args = node.items[1:] if is_call(node) else ()
    if head in ('rel', 'vox', 'pixels'):
        return node
    if head in ('size-of', 'generate', 'fill'):
        return size_source(args[0], facts, seen) if args else None
    items = next((items for n, items in typing(facts).lifts if n.path == node.path), ())
    return next((size_source(a, facts, seen) for a in items if shows_raster(a, facts)), None)


def dims_of_size(node, facts):
    """A raster of (rel …) or (pixels …) has two dimensions, one of (vox …) three (RASTER-04)."""
    source = size_source(node, facts)
    return None if source is None else {'rel': 2, 'vox': 3, 'pixels': 2}[source.items[0].text]
```

Ein `select` zeigt ein Raster, sobald seine Bedingung oder eine seiner Seiten eines zeigt; als Bedingung eines `if` auf der Ebene seiner Form ist es dann ein Fehler ([[GPU-30]]):

```fuga finding=E-LIFT-01@1 size=2x1
(if (select true (generate (rel 1.0) (fn [p] true)) (generate (rel 1.0) (fn [p] false))) 1.0 2.0)
```

```fuga finding=E-LIFT-01@1 size=2x1
(if (select (generate (rel 1.0) (fn [p] true)) true false) 1.0 2.0)
```

![[RASTER-15]]

![[RASTER-16]]

![[RASTER-67]]

![[RASTER-68]]

![[RASTER-17]]

![[RASTER-62]]

![[RASTER-63]]

![[RASTER-64]]

![[RASTER-18]]

![[RASTER-19]]

![[RASTER-20]]

![[RASTER-65]]

![[RASTER-66]]

![[RASTER-21]]

![[RASTER-22]]

![[RASTER-23]]

![[RASTER-24]]

![[RASTER-25]]

![[RASTER-26]]

![[RASTER-27]]

![[RASTER-28]]

![[NR-79]]

![[NR-107]]

## Lifting

Ein Texel-Operator, der Raster bekommt, rechnet Texel für Texel über ihre gemeinsame Größe ([[RASTER-30]]). Sind zwei verschieden, scheitert der Ausdruck ([[RASTER-24]]), auch wo eines davon eine Zelle gelesen hat: Ohne Swap ändert sich die Größe eines Rasters in einer Zelle nur mit der Bezugsgröße ([[RASTER-76]]), und wie dann umgerechnet wird, sagen [[RASTER-58]] und [[RASTER-77]].

```python
FORMATS = {}              # the class of a value -> function giving it as a raster holds it; any other keeps its bits (RASTER-50; 76-camera: Color)


def raster(size, texels):
    """A raster of this size with these texels, each in its format (RASTER-51), a record field by field."""
    return Raster(size, tuple(in_format(x) for x in texels))


def in_format(texel):
    if hasattr(texel, 'fields'):
        return replace(texel, fields=tuple((name, in_format(value)) for name, value in texel.fields))
    return FORMATS.get(type(texel), lambda x: x)(texel)


def on_gpu(run):
    """The same run in a GPU body: a value on the GPU is its texel there (GPU-70)."""
    return replace(run, here=lambda value: value.texels[0] if isinstance(value, Raster) and not value.size else value)


def by_parts(compute, *texels):
    """What compute gives for the numbers, the Bool or the cases of texels of one type: each direction of a vector, each
    channel of a color and each field of a record by itself (RASTER-08, RASTER-81)."""
    first = texels[0]
    if hasattr(first, 'fields'):
        return replace(first, fields=tuple((name, by_parts(compute, *(dict(x.fields)[name] for x in texels))) for name, _ in first.fields))
    parts = next((slot for slot in ('components', 'channels') if hasattr(first, slot)), None)
    if parts is None:
        return compute(*texels)
    return replace(first, **{parts: tuple(compute(*xs) for xs in zip(*(getattr(x, parts) for x in texels)))})


def over_texels(args, compute, what):
    """compute with these arguments; where some are rasters, for each texel of their common size, with the texel at the same
    place of each raster, a value of the CPU and a raster with no dimension for every texel."""
    rasters = [a for a in args if isinstance(a, Raster)]
    if not rasters:
        return compute(list(args))
    size = common_size(rasters, what)
    return raster(size, (compute([texel_of(a, k) for a in args]) for k in range(math.prod(size))))


OVER_TEXELS[0] = over_texels


def texel_of(value, k):
    """The k-th texel of a raster in the order of the rows; a raster with no dimension and a value of the CPU are the same for every texel."""
    if not isinstance(value, Raster):
        return value
    return value.texels[k if value.size else 0]
```

Der Delegate von `generate` ist ein GPU-Körper, ebenso der Körper eines Operators, den ein Aufruf über einen Wert der GPU liftet ([[GPU-05]]). Steht als Delegate ein Name, den ein `let` an einen `fn` bindet, ist dessen Körper der GPU-Körper; eine Liste, die er dort liest, hält an [[NR-54]] ([[GPU-41]]):

```fuga clean open=NR-54 size=2x1
(let [xs [1.0 2.0]
      g (fn [p] (sum xs))]
  (generate (rel 1.0) g))
```

Eine Bedingung in einem solchen Körper steht nicht auf der obersten Ebene und darf an einem Raster lesen ([[GPU-30]]); wie `if` über einem Wert der GPU rechnet, sagen die Typen:

```fuga clean open=raster-signatures size=2x1
(let [a (generate (rel 1.0) (fn [p] 1.0))
      g (fn [p] (if (< (sample a p.uv) 0.5) 1.0 2.0))]
  (generate (rel 1.0) g))
```

```python
GPU_BODIES.append(lambda facts: [n.items[2] for n in facts.notes.get('generate', [])])     # the delegates of generate (GPU-05)
```

![[RASTER-29]]

![[RASTER-30]]

![[RASTER-31]]

![[RASTER-32]]

![[RASTER-33]]

## Bedingungen

![[RASTER-34]]

![[RASTER-35]]

![[RASTER-36]]

![[RASTER-37]]

![[RASTER-38]]

![[RASTER-39]]

![[RASTER-40]]

![[RASTER-41]]

## Lesen: `texel`, Randregeln und `sample`

`(texel r lage)` liest den Texel an einer Lage, im Modell an `p.px`; `(sample r lage)` liest an einer Lage im Raum von 0 bis 1 ([[RASTER-12]]), im Modell an `p.uv` und `p.uvw`. Eine Lage ist ein Vektor der Bibliothek ([[LIB-30]]), auch einer, den `ivec2` baut ([[LIB-31]]):

```fuga clean value=gpu[7] size=2x1
(let [r (generate (rel 1.0) (fn [p] 7))]
  (texel r (ivec2 1 0)))
```

```python
@form('texel')
def eval_texel(node, env, run):
    (r, at), options = [evaluate(a, env, run) for a in call_parts(node)[0]], call_parts(node)[1]
    return raster((), [texel_at(r, at.components, edge_of(options, node), run)])


EDGES = {}                # edge rule -> function(index, number of texels) giving the index read, None for the neutral value
```

Was `texel` und `sample` lesen, ist ein Wert auf der GPU; im Delegate von `generate` ist er der Texel ([[RASTER-09]]). `texel` liest an einer Lage aus `Int`, so vielen Richtungen, wie das Raster hat, sonst sagen die Typen, was gilt:

```fuga clean open=raster-signatures size=2x1
(let [a (generate (rel 1.0) (fn [p] 1.0))]
  (generate (rel 1.0) (fn [p] (texel a p.uv))))
```

```fuga clean open=raster-signatures
(let [w (generate (vox 2 1 1) (fn [p] 1.0))]
  (texel w (vec3 0.0 0.0 0.0)))
```

![[RASTER-42]]

![[RASTER-43]]

![[RASTER-44]]

![[RASTER-69]]

![[NR-80]]

![[RASTER-45]]

![[RASTER-46]]

![[RASTER-47]]

![[RASTER-48]]

![[RASTER-49]]

![[RASTER-61]]

![[RASTER-74]]

![[RASTER-75]]

![[NR-83]]

## Formate

![[RASTER-50]]

![[RASTER-51]]

![[RASTER-52]]

![[RASTER-53]]

## Aggregate

![[RASTER-54]]

![[RASTER-55]]

![[RASTER-56]]

## Zustand pro Pixel

![[RASTER-57]]

![[RASTER-58]]

![[RASTER-59]]

![[RASTER-60]]

![[RASTER-76]]

![[RASTER-77]]

![[RASTER-70]]

![[RASTER-71]]

![[RASTER-72]]

![[RASTER-73]]

Ein `prev` mit anderen Angaben als `:resize` bleibt beim Kasten `rewrites` ([[40-state]]):

```fuga clean open=rewrites size=2x1
(let [s (prev s (generate (rel 1.0) (fn [p] 1.0)) :reset)]
  s)
```

![[NR-82]]

![[NR-84]]

![[NR-106]]

## Islands außer `main`

Das Modell kennt Islands ([[60-islands]]), aber eine Bezugsgröße nur für `main`, und ob eine `:exact`-Island GPU-Zustand, einen GPU-Pool oder `readback` hat, prüft es nicht. Ebenso wenig kennt es die Bezugsgröße dort, wo der Host den `:default` eines `Control` auswertet ([[PORT-37]]).

> [!missing] island-rasters
> Raster und GPU in einer Island außer `main`: ihre Bezugsgröße aus `:size` am Kopf oder aus ihrem ersten Ausgang ([[RASTER-16]], [[ISLAND-12]]), `(rel k)` in ihr ([[RASTER-17]]) und was in einer `:exact`-Island nicht geht ([[GPU-32]], [[GPU-52]], [[GPU-64]], [[GPU-65]], [[GPU-66]]). Das Modell hält an einer Größe hinter `:size` am Kopf einer Island an (was dort sonst steht, melden [[RASTER-67]] und [[RASTER-68]]) und an jeder Island außer `main` und jedem `:default` eines `Control`, die in ihrem Kopf, in ihrem Körper oder über einen Aufruf ein `(rel k)`, einen Wert auf der GPU oder `readback` erreichen. Wo der Text einen Befund verlangt, etwa `E-GROESSE-02` an `(rel k)` in einer Island ohne `:size` und ohne Ausgang ([[RASTER-17]]), zeigt ihn das Modell deshalb nicht.

```fuga open=island-rasters size=2x1
(defisland a :tick 60 :out [(n Int :init 0)]
  (let [s (rel 0.5)] (send 1 -> n)))
```

```fuga open=island-rasters
(defisland a :tick 60
  (generate (vox 2 1 1) (fn [p] 1.0)))
```

Ebenso über Aufrufe, und an `readback`, auch wo der Text nicht zeigt, dass sein Wert auf der GPU liegt; ob `readback` einen Wert der CPU nehmen kann, sagen die Typen:

```fuga open=island-rasters
(defop pegel [] -> Float (readback (mean (generate (vox 1 1 1) (fn [p] 1.0)) :else 0.0) 0.0))
(defop doppelt [] -> Float (* 2.0 (pegel)))
(defisland a :tick 60 :out [(h Float :init 0.0)]
  (send (doppelt) -> h))
```

```fuga open=island-rasters
(defisland a :tick 60 :out [(h Float :init 0.0)]
  (send (readback 1.0 0.0) -> h))
```

Ebenso im `:default` eines `Control`, auch wenn niemand es liest:

```fuga open=island-rasters size=2x1
(Control c :default (mean (generate (rel 1.0) (fn [p] 0.5)) :else 0.0))
1
```

Ebenso ein `draw` mit `:depth true`, auch wo der Text an seinem Wert kein Raster zeigt ([[DRAW-21]]):

```fuga open=island-rasters size=2x1
(Control c :default
  (let [b (draw (mesh [(vec2 -1.0 1.0) (vec2 1.0 1.0) (vec2 -1.0 -1.0)]) :depth true
                :fragment (fn [f i] (rgb 1.0 1.0 1.0)))]
    b.depth))
(control c)
```

Und ein `draw-strokes` mit `:depth true` ([[DRAW-54]]):

```fuga open=island-rasters size=2x1
(defrecord Spur (curve (Curve Vec2)) (width Float) (color Color))
(Control c :default
  (let [p (vec2 0.0 0.0)
        b (draw-strokes [(Spur :curve (curve [p p p p]) :width 1.0 :color (rgb 1.0 1.0 1.0))] :depth true)]
    b.depth))
(control c)
```

In `main` rechnet dasselbe:

```fuga clean value=2x1[0.5;0.5] size=2x1
(generate (rel 1.0) (fn [p] 0.5))
```

```python
def island_reach(facts):
    """Each island other than main, with the places it reaches: its defisland and, through calls, the bodies of a
    defop and of a fn whose name a let binds; the declaration of a Control, whose :default main does not compute, too."""
    found = []
    for node in facts.notes.get('islands', []) + facts.notes.get('controls', []):
        places, todo = [node.path], [node.path]
        while todo:
            for callee, _ in called_from(todo.pop(), facts):
                if callee not in places:
                    places.append(callee)
                    todo.append(callee)
        found.append((node, places))
    return found


def in_other_island(node, facts):
    """Does an island other than main reach this node?"""
    return any(lies_in(node.path, place) for _, places in island_reach(facts) for place in places)


def main_reach(facts):
    """The places main computes: each form at the top level that is neither a defop nor an island, and, through
    calls, the bodies of a defop and of a fn whose name a let binds."""
    others = [node.path for node, _ in facts.notes.get('defops', [])] + [node.path for node in facts.notes.get('islands', [])]
    places = [node.path for node in facts.top if node.path not in others]
    todo = list(places)
    while todo:
        for callee, _ in called_from(todo.pop(), facts):
            if callee not in places:
                places.append(callee)
                todo.append(callee)
    return places


def in_uncalled_defop(node, facts):
    """Does this node lie in the body of a defop that main does not reach? Where no other island reaches it either,
    nothing measures it (RASTER-64)."""
    return (any(lies_in(node.path, d.path) for d, _ in facts.notes.get('defops', []))
            and not any(lies_in(node.path, place) for place in main_reach(facts)))


ON_GPU = set()            # heads whose value lies on the GPU also where the text shows no raster in it (77-draw)


def head_sizes(facts):
    """What stands behind :size at the head of each island."""
    heads = [island_head(node) for node in facts.notes.get('islands', [])]
    return [head.get(':size') for head in heads if head is not None and head.get(':size') is not None]


def rasters_in_islands(facts):
    """What stands behind :size, RASTER-67 and RASTER-68 check; the box holds only where it is a size."""
    for value in head_sizes(facts):
        if not no_size_at(value, facts) and rel_at(value, facts) is None:
            leave_open(facts, 'island-rasters', f':size in Zeile {value.line}')
    for _, places in island_reach(facts):
        found = [n for n in calls_of(facts, lambda head: True) if any(lies_in(n.path, place) for place in places)
                 and not any(lies_in(n.path, value.path) for value in head_sizes(facts))
                 and (built_in(n, facts) in ('rel', 'readback') or built_in(n, facts) in ON_GPU or shown(n, facts) is not None)]
        if found:
            leave_open(facts, 'island-rasters', f'eine Island außer main oder der :default eines Control erreicht in Zeile {found[0].line} (rel k), einen Wert auf der GPU oder readback')


AFTER.append(rasters_in_islands)
```

## Kleine Programme

Was dieses Kapitel den kleinen Programmen des Treibers beisteuert (`{}` steht für einen Ausdruck), nach [[ADR-0061]] nur in Programmen bis 4 Knoten. Was eine Form verlangt, steht fest im Muster und zählt keinen Knoten: der Delegate als `fn` mit dem Parameter `x`, den der Treiber wie jeden Namen `x` umbenennt, und die übrigen Richtungen einer Größe und einer Lage. Der Treiber nennt keine Bezugsgröße; ein Raster aus `(rel k)` ist dort deshalb `E-GROESSE-02` ([[RASTER-17]]).

```small 4
(generate (vox {} 1 1) (fn [x] {}))
(generate (rel {}) (fn [x] {}))
(size-of {})
(select {} {} {})
(texel {} (ivec3 {} 0 0))
(sample {} (vec3 {} 0.5 0.5))
```

## Was das Modell noch nicht enthält

> [!missing] raster-signatures
> Die Typen der Raster, des Parameters `p` von `generate` und der Vektoren, die er hält (die übrigen kennt er, [[LIB-30]]), und die Signaturen der Formen dieses Kapitels und von [[66-gpu]], etwa `generate`, `rel`, `vox`, `texel`, `sample`, `select`, `size-of` und `readback`, kennt der Prüfer der Typen ([[54-types]]) nicht: Für ihn hat ein solcher Wert einen Typ, der zu jedem passt, und was davon abhängt, prüft er nicht weiter, wie bei einem Loch ([[TYPE-07]]); anders als an einem Loch rechnet das Programm weiter. Wo ein Argument einer dieser Formen nicht passt, hält das Modell an. Es hält auch an, wo es nicht sagen kann, ob ein Raster zu dem Typ passt, den ein anderer Wert dort haben muss, und dann auch neben einem Befund, dessen es sicher ist: in den Zweigen eines `if` oder eines `match`, unter den Elementen einer Liste und zwischen dem Startwert eines `prev` und dem, was es in die Zelle schreibt, wo dort ein Raster steht, das der Text als Raster zeigt ([[66-gpu]]) oder das am Ende den Typ eines Rasters hat, außer der Text zeigt dort lauter Raster derselben Dimension mit Texeln derselben Art; und beim Rechnen, wo ein Wert ankommt, den ein Typ verböte: an einem Operator Werte verschiedener Art oder eine, auf der er nicht rechnet ([[20-expressions]]), als Bedingung etwas anderes als ein `Bool`, ein Feldpfad auf einen Wert ohne dieses Feld, ein Muster an einem Wert, der kein Fall ist ([[58-match]]), als Texel etwas anderes als eine Zahl oder ein `Bool` ([[RASTER-09]]), an einem `defop`, das es liftet, ein Texel, das nicht den Typ seines Parameters hat, und an einem, das es nicht liftet, ein Raster ([[RASTER-31]]), ein Raster als Argument eines `fn`, den der Text aufruft, als Feld eines Records oder als Nutzlast eines Falls, ein Raster in einem Pool oder nach `append` in einer Liste neben einem Element, das kein Raster derselben Größe mit Texeln derselben Art ist, als `:capacity` eines Pools etwas anderes als ein `Int`, ein Aufruf eines Werts, der keine Funktion ist, ein `readback`, dessen Wert eine andere Art hat als sein Startwert ([[GPU-53]]), ein Raster als Sammlung eines `for-each` oder eines Aggregats ([[EACH-05]], [[COLL-46]]), an `dot`, `length`, `distance` und `normalize` etwas anderes als ein Vektor ([[LIB-36]]), an `or-else` etwas anderes als eine `Option` ([[LIB-45]]) und an einer Methode, deren Instanz am Typ hängt ([[RASTER-32]]); über einem Wert auf der GPU an `hash`, `hash-float`, `random`, `random2`, `random3`, `id-of` und `new-id`, die ihn nicht als seinen Texel nehmen, auch nicht im GPU-Körper ([[75-identity]]); und wo ein `for-each` über einen Pool Elemente gibt, deren Typ davon abhängt ([[EACH-03]]).

Wo der Text ein Raster neben einem anderen Wert zeigt, hält das Modell an, ebenso neben einem Raster anderer Dimension oder mit Texeln anderer Art, und wo er die Art der Texel nicht zeigt, wie am Feld des Parameters eines `fn`, den ein `let` bindet:

```fuga clean open=raster-signatures size=2x1
(if true 2.0 (generate (rel 1.0) (fn [p] 1.0)))
```

```fuga clean open=raster-signatures size=2x1
[(generate (rel 1.0) (fn [p] 1.0)) 1.0]
```

```fuga clean open=raster-signatures size=2x1
(defenum Stufe (Hoch) (Tief))
(match (Hoch) ((Hoch) (generate (rel 1.0) (fn [p] 1.0))) ((Tief) 2.0))
```

```fuga clean open=raster-signatures size=2x1
(let [s (+ (prev s 0.0) (generate (rel 1.0) (fn [p] 1.0)))] s)
```

```fuga clean open=raster-signatures size=2x1
(if false
  (let [r (generate (rel 1.0) (fn [p] 1.0))
        s (prev r 0.0)]
    1)
  2)
```

```fuga clean open=raster-signatures size=2x1
(if true (generate (rel 1.0) (fn [p] 1.0)) (generate (vox 2 1 1) (fn [p] 1.0)))
```

```fuga clean open=raster-signatures size=2x1
(if true (generate (rel 1.0) (fn [p] 1)) (generate (rel 1.0) (fn [p] 1.0)))
```

```fuga clean open=raster-signatures size=2x1
(let [g (fn [p] p.uv.x)]
  (if true (generate (rel 1.0) g) (generate (rel 1.0) (fn [p] 0.5))))
```

Ebenso, wo der Delegate das Ergebnis eines Aufrufs ist: Welche Texel er gibt, zeigt der Text nicht:

```fuga clean open=raster-signatures size=2x1
(let [mache (fn [] (fn [p] 1.0))]
  (if true (generate (rel 1.0) (mache)) (generate (rel 1.0) (fn [p] 1.0))))
```

Fehlt `generate` ein Argument, zeigt der Text an ihm kein Raster, und was es dort neben dem Vergleich ist, sagen die Typen:

```fuga clean open=raster-signatures
(let [i (generate)]
  (generate (vox 2 2 1) (fn [p] (if (= i i) 1.0 0.0))))
```

Ein Name, den nichts bindet, hält das Modell an `library` an, auch als Delegate und vor einem Feld:

```fuga clean open=library size=2x1
(if true (generate (rel 1.0) h) (generate (rel 1.0) (fn [p] 1.0)))
```

```fuga clean open=library size=2x1
(if true (generate (rel 1.0) (fn [p] 1.0)) (generate (rel 1.0) (fn [p] q.px)))
```

Ebenso, wo der Text kein Raster zeigt, der Wert am Ende aber den Typ eines Rasters hat, wie hier das Ergebnis eines `fn`:

```fuga clean open=raster-signatures size=2x1
(let [f (fn [k] (generate (rel 1.0) (fn [p] k)))
      r (f 1.0)]
  (if true r 1.0))
```

Zeigt er dort lauter Raster derselben Dimension mit Texeln derselben Art, rechnet es; neben einem Befund hält es an:

```fuga clean value=2x1[1.0;1.0] size=2x1
(if true (generate (rel 1.0) (fn [p] 1.0)) (generate (rel 1.0) (fn [p] 2.0)))
```

```fuga clean value=2x1[0.25;0.75] size=2x1
(if true (generate (rel 1.0) (fn [p] p.uv.x)) (generate (rel 1.0) (fn [p] 2.0)))
```

Den Wert bisher, den der Delegate einer Schleife bekommt, zeigt der Text wie ihren Startwert ([[66-gpu]]), bei `fold` wie bei `iterate`, `iterate-until` und `iterate-all`:

```fuga clean value=2x1[3.0;3.0] size=2x1
(fold (generate (rel 1.0) (fn [p] 0.0)) [1.0 2.0] (fn [acc x] (if true (+ acc x) acc)))
```

```fuga clean value=2x1[2.0;2.0] size=2x1
(iterate (generate (rel 1.0) (fn [p] 0.0)) 2 (fn [r i] (if true (+ r 1.0) r)))
```

```fuga clean value=2x1[2.0;2.0] size=2x1
(iterate-until (generate (rel 1.0) (fn [p] 0.0)) (fn [r i] (if true (+ r 1.0) r)) (fn [r] false) :max 2)
```

```fuga clean value=[2x1[0.0;0.0]|2x1[1.0;1.0]|2x1[2.0;2.0]] size=2x1
(iterate-all (generate (rel 1.0) (fn [p] 0.0)) 2 (fn [r i] (if true (+ r 1.0) r)))
```

Das gilt auch für Raster mit drei Dimensionen und für ein `if`, das selbst zwei solche Raster wählt:

```fuga clean value=2x1x1[1.0;1.0] size=2x1
(if true (generate (vox 2 1 1) (fn [p] 1.0)) (generate (vox 2 1 1) (fn [p] 2.0)))
```

```fuga clean value=2x1[1.0;1.0] size=2x1
(if true (if true (generate (rel 1.0) (fn [p] 1.0)) (generate (rel 1.0) (fn [p] 2.0))) (generate (rel 1.0) (fn [p] 3.0)))
```

```pycon
>>> facts = gather(read('(if 1 2.0 (generate (rel 1.0) (fn [p] 1.0)))'))
>>> list(typing(facts).found), facts.undetermined
([('E-TYP-09', 1)], ['raster-signatures: die Zweige des if in Zeile 1: ein Raster neben einem Wert, dessen Typ dazu der Prüfer nicht sieht'])
```

Beim Rechnen hält es an, wo ein Wert ankommt, den ein Typ verböte:

```fuga clean open=raster-signatures size=2x1
(+ (generate (rel 1.0) (fn [p] 1)) 0.5)
```

```fuga clean open=raster-signatures size=2x1
(< (generate (rel 1.0) (fn [p] 1.0)) "a")
```

```fuga clean open=raster-signatures size=2x1
(defop gleich [(x Float)] -> Float x)
(gleich (generate (rel 1.0) (fn [p] 1)))
```

```fuga clean open=raster-signatures size=2x1
(select (generate (rel 1.0) (fn [p] (< p.uv.x 0.5))) 1 2.0)
```

```fuga clean open=raster-signatures size=2x1
(/ (generate (rel 1.0) (fn [p] 1)) 0.5)
```

```fuga clean open=raster-signatures size=2x1
(mod (generate (rel 1.0) (fn [p] 1.5)) 2)
```

```fuga clean open=raster-signatures size=2x1
(not (generate (rel 1.0) (fn [p] 1.0)))
```

```fuga clean open=raster-signatures size=2x1
(let [r (generate (rel 1.0) (fn [p] 1.0))]
  r.x)
```

```fuga clean open=raster-signatures size=2x1
(defenum Stufe (Hoch) (Tief))
(let [r (generate (rel 1.0) (fn [p] 1.0))]
  (generate (rel 1.0) (fn [p] (match (texel r p.px) ((Hoch) 1.0) ((Tief) 2.0)))))
```

```fuga clean open=raster-signatures size=2x1
(append (pool Int :capacity 2) [(generate (rel 1.0) (fn [p] 1.0))])
```

```fuga clean open=raster-signatures size=2x1
(append [1.0] [(generate (rel 1.0) (fn [p] 1.0))])
```

```fuga clean open=raster-signatures size=2x1
(append [(generate (rel 1.0) (fn [p] 1))] [(generate (rel 1.0) (fn [p] 1.0))])
```

Ein Raster aus `Vec2` neben einem aus `Vec3`, wie `draw` sie in einem Record geben kann ([[DRAW-38]]). Das Modell hält hier schon, weil es die Texel eines Rasters aus Vektoren nicht liest (`known_texels` oben); an den Texeln allein sähe es die beiden nicht auseinander:

```fuga clean open=raster-signatures size=1x1
(defrecord Lage (a Vec2) (b Vec3))
(let [d (draw (mesh [(vec2 -1.0 1.0) (vec2 1.0 1.0) (vec2 -1.0 -1.0)]) :blend :replace :fragment (fn [f i] (Lage :a (vec2 1.0 0.0) :b (vec3 1.0 0.0 0.0))))]
  (append [d.a] [d.b]))
```

```fuga clean open=raster-signatures size=2x1
(let [f (fn [x] [x 1.0])]
  (count (f (generate (rel 1.0) (fn [p] 1.0)))))
```

```fuga clean open=raster-signatures size=2x1
(defrecord Bild (r Float))
(let [b (Bild :r (generate (rel 1.0) (fn [p] 1.0)))]
  b.r)
```

```fuga clean open=raster-signatures size=2x1
(defrecord Bild (r Float))
(let [b (with (Bild :r 1.0) :r (generate (rel 1.0) (fn [p] 1.0)))]
  b.r)
```

Auch ein Raster in einer Liste oder in einem Fall, die im Feld stehen, hat den Typ nicht, den das Feld verlangt:

```fuga clean open=raster-signatures size=2x1
(defrecord Bild (rs (List Float)))
(let [b (Bild :rs [(generate (rel 1.0) (fn [p] 1.0))])]
  (count b.rs))
```

```fuga clean open=raster-signatures size=2x1
(defrecord Bild (o (Option Float)))
(let [b (Bild :o (Some (generate (rel 1.0) (fn [p] 1.0))))]
  (match b.o ((Some r) 1) ((None) 0)))
```

`Some` verlangt keinen Typ für seinen Payload ([[LIB-44]]); dort rechnet das Modell weiter:

```fuga clean value=1 size=2x1
(match (Some (generate (rel 1.0) (fn [p] 1.0))) ((Some r) (count [r])) ((None) 0))
```

Ebenso hält es an diesen Stellen an:

```fuga clean open=raster-signatures size=2x1
(pool Int :capacity (generate (rel 1.0) (fn [p] 1)) :domain :cpu)
```

```fuga clean open=raster-signatures size=2x1
(generate (rel 1.0) (fn [p] (p 1)))
```

```fuga clean open=raster-signatures size=2x1 ticks=2
(readback (mean (generate (rel 1.0) (fn [p] 1.0)) :else 0.0) true)
```

Wo die Werte passen, rechnet es:

```fuga clean value=2x1[1.5;1.5] size=2x1
(+ (generate (rel 1.0) (fn [p] 1.0)) 0.5)
```

```fuga clean value=2 size=2x1
(count (append [(generate (rel 1.0) (fn [p] 1.0))] [(generate (rel 1.0) (fn [p] 2.0))]))
```

```fuga clean value=1 size=2x1
(count (append [] [(generate (rel 1.0) (fn [p] 1.0))]))
```
