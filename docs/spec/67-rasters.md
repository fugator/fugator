---
type: chapter
title: "Raster"
status: draft
date: 2026-12-14
needs:
  - "[[56-records]]"
  - "[[58-match]]"
  - "[[59-interfaces]]"
  - "[[63-transitions]]"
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
    parts = call_parts(node)
    if parts is None or len(parts[0]) != CALLS[head][0] or set(parts[1]) - set(CALLS[head][1]):
        return unread(node, scope, facts, 'raster-signatures', f'{head} in Zeile {node.line} mit anderen Argumenten oder Angaben')
    facts.note(head, node)
    if head == 'generate':
        facts.note('delegates', parts[0][1].path)
    for a in parts[0] + [v for v in parts[1].values() if not is_keyword(v)]:
        scan(a, scope, owner, facts)


for head in CALLS:
    SCANNERS[head] = scan_raster_call


RASTER = Con('?', raster=True)


def raster_shown(node, facts):
    """What the text shows of a raster here: its dimensions (66-gpu) and the kind of its texels, None for a kind it
    does not show; None where it shows no raster. A value on the GPU is one with no dimension (RASTER-03), except in
    what runs on the GPU, where every value lies there."""
    dims = shown(node, facts)
    return (dims, texels_shown(node, facts)) if dims in (2, 3) or dims == 0 and runs_on_cpu(node.path, facts) else None


def runs_on_cpu(path, facts, seen=()):
    """Does what stands here run on the CPU: outside every body, or in a fn or defop that something there calls or gets,
    other than what takes it to the GPU (GPU-05)?"""
    bodies = {body: [] for body, line in gpu_bodies(facts)}      # the body of a loop over a pool on the GPU has no name
    bodies |= {fn.path: [fn] for fn, owner in facts.notes.get('fns', [])}
    bodies |= {defop.path: [use for use, d in bare_operator_names(facts) if d is defop] for defop, b in facts.notes.get('defops', [])}
    around = max((b for b in bodies if lies_in(path, b) and path != b), key=len, default=None)
    if around is None or around in seen:
        return around is None
    places = [call.path for call, defop in operator_calls(facts) if defop.path == around]
    for value in bodies[around]:
        calls, elsewhere = goes_to(value, facts)
        places += [call for call, args in calls] + elsewhere
    to_gpu = [at for hook in GPU_BODIES for body, line, at in hook(facts)]
    return any(place not in to_gpu and runs_on_cpu(place, facts, seen + (around,)) for place in places)


def texels_shown(node, facts, seen=()):
    """The kind of a value, or of the texels of a raster, where the text shows it: as GPU-40 sees it, and further
    through the name a delegate of a loop binds to the value so far, through a fn a let binds as the delegate of
    generate, and at the fields of the place that a delegate of generate gets (RASTER-10, RASTER-11)."""
    if node.path in seen:
        return None
    seen += (node.path,)
    if begins_with_name(node):
        return field_of_place(node, facts)
    if is_name(node):
        e = bound_expression(node, facts) or loop_start(node, facts)
        return None if e is None else texels_shown(e, facts, seen)
    node = as_read(node, facts)
    head = built_in(node, facts)
    args = node.items[1:] if is_call(node) else ()
    if head == 'generate' and len(args) == 2:
        f = delegate_fn(args[1], facts)
        return None if f is None else texels_shown(fn_parts(f)[1][-1], facts, seen)
    if head in AGGREGATES:                               # over a raster, of the kind of its texels; a count is an Int
        return int if head == 'count' else texels_shown(args[0], facts, seen) if args else None
    if head == 'pool':
        return {'Int': int, 'Float': float, 'Bool': bool}.get(text_of(args[0])) if args else None
    if head in ('append', 'filter', 'texel', 'sample'):  # of the kind of the pool or of the raster they read
        return texels_shown(args[0], facts, seen) if args else None
    if head in ('if', 'select', 'prev'):
        args = args[1:]
    if head == 'let':
        parts = let_parts(node)
        args = () if parts is None else (parts[2][-1],)
    if head in ('<', '=', 'not') or head not in OPERATORS and head not in ('if', 'select', 'prev', 'let'):
        return kind_shown(node, facts)
    return next((k for k in (texels_shown(a, facts, seen) for a in args) if k is not None), None)


def delegate_fn(node, facts):
    """The fn written as a delegate here, or the one a let binds to the name written here; None for anything else."""
    e = bound_expression(node, facts) if is_name(node) else node
    return e if built_in(e, facts) == 'fn' and fn_parts(e) is not None else None     # built_in(None) is None


def generated(node, facts, t):
    """The type of the texels of the generate written here, that of the body of its delegate; None for anything else."""
    node = as_read(node, facts)
    if built_in(node, facts) == 'generate' and len(node.items) == 3 and delegate_fn(node.items[2], facts) is not None:
        return final_type(fn_parts(delegate_fn(node.items[2], facts))[1][-1], t)
    return None


def field_of_place(node, facts):
    """The kind of a field of the place a delegate of generate gets: Int at px and size, Float at uv and uvw; None elsewhere,
    also at a fn that a let binds, which may be called as well."""
    binding = next((use.binding for use in facts.uses if use.path == node.path), None)
    delegates = {g.items[2].path for g in facts.notes.get('generate', [])}     # each generate that scan read
    if binding is not None and binding.index == 0 and binding.place in delegates and built_in(node_at(facts, binding.place), facts) == 'fn':
        return {'px': int, 'size': int, 'uv': float, 'uvw': float}.get(node.text.split('.')[1])
    return None


UNKNOWN.append(raster_shown)


def without_signature(node, t):
    """The type of a form of this chapter: its arguments get theirs, what stays open in them, such as the type of p,
    nothing fixes, and the form has a type that fits every type (box raster-signatures); that of generate and select
    is a raster. A call that scan did not read has nothing more to type."""
    if any(n.path == node.path for n in t.facts.notes.get(node.items[0].text, [])):
        t.give_up(*[type_of(a, t) for a in node.items[1:]])
    return RASTER if node.items[0].text in ('generate', 'select') else ANY


for head in CALLS:
    TYPERS[head] = without_signature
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


KIND_NAMES[Vector] = lambda v: f"{'Vec' if {kind(x) for x in v.components} == {'Float'} else 'IVec'}{len(v.components)}"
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
    if not (isinstance(r, Raster) and r.size):
        not_modelled('raster-signatures', f'size-of in Zeile {node.line} mit {show_value(r)}')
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
    node = as_read(node, facts)
    head = built_in(node, facts)
    args = node.items[1:] if is_call(node) else ()
    if head in ('rel', 'vox', 'pixels'):
        return node
    if head in ('size-of', 'generate'):
        return size_source(args[0], facts, seen) if args else None
    if head in OPERATORS or head == 'select' or any(c.path == node.path for c, _ in operator_calls(facts)):
        return next((size_source(a, facts, seen) for a in args if shows_raster(a, facts, seen)), None)
    return None


def dims_of_size(node, facts, seen):
    """A raster of (rel …) or (pixels …) has two dimensions, one of (vox …) three (RASTER-04)."""
    source = size_source(node, facts, seen)
    return None if source is None else {'rel': 2, 'vox': 3, 'pixels': 2}[source.items[0].text]


GPU_FORMS['generate'] = lambda node, facts, seen: next((dims_of_size(size, facts, seen) for size in node.items[1:]), None)
GPU_FORMS['select'] = lambda node, facts, seen: widest([shown(a, facts, seen) for a in node.items[1:]])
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

![[RASTER-79]]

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
def over_texels(args, compute, node=None):
    """compute with these arguments; where some are rasters, for each texel of their common size, with the texel at the same
    place of each raster, a value of the CPU and a raster with no dimension for every texel."""
    rasters = [a for a in args if isinstance(a, Raster)]
    if not rasters:
        return compute(list(args))
    for r in rasters:
        known_texels(r, node)
    size = common_size(rasters, node)
    return Raster(size, tuple(compute([texel_of(a, k) for a in args]) for k in range(math.prod(size))))


def known_texels(r, where):
    """The model computes over rasters of numbers and Bool. A raster of Color or of vectors, as draw gives it (77-draw),
    it holds, shows and passes on; what reads its texels stops (box raster-signatures), for its format has 16 bits
    (RASTER-50) and the model does not round there."""
    if r.texels and not isinstance(r.texels[0], (bool, int, float)):
        not_modelled('raster-signatures', f'{where or "ein Texel-Operator"} liest ein Raster aus {show_value(r.texels[0])}')


def read_texels(r, where):
    """What reads a texel at a place takes a raster of cases as it is; only a texel with 16 bits stops (known_texels)."""
    if not (r.texels and isinstance(r.texels[0], Case)):
        known_texels(r, where)


def texel_of(value, k):
    """The k-th texel of a raster in the order of the rows; a raster with no dimension and a value of the CPU are the same for every texel."""
    if not isinstance(value, Raster):
        return value
    return value.texels[k if value.size else 0]


def no_raster_among(original):
    """append: a raster as an element of a list or a pool has a type the checker did not see (box raster-signatures);
    the model computes on only where all elements of a list are rasters of one size with texels of one kind."""
    def evaluate_append(node, env, run):
        value = original(node, env, run)
        elements = [v for v in (value.places if isinstance(value, Pool) else value) if v is not EMPTY]
        if any(isinstance(v, Raster) for v in elements):
            if isinstance(value, Pool) or not all(isinstance(v, Raster) and v.size == elements[0].size for v in elements):
                not_modelled('raster-signatures', f'append in Zeile {node.line}: ein Raster neben einem anderen Element')
            one_kind(f'append in Zeile {node.line}', [t for v in elements for t in v.texels], ())
        return value
    return evaluate_append


class FnOverRaster(Function):
    """A fn that a call in the text gives a raster: whether it fits the parameter, the checker did not see, and only
    operators are lifted (RASTER-31; box raster-signatures)."""

    def __call__(self, args, run, call):
        if is_call(call) and call.items[0].text not in FORMS and any(isinstance(a, Raster) for a in args):
            not_modelled('raster-signatures', f'der Aufruf in Zeile {call.line} gibt einem fn ein Raster')
        return Function.__call__(self, args, run, call)


def fn_over_rasters(original):
    def evaluate_fn(node, env, run):
        made = original(node, env, run)
        return FnOverRaster(made.node, made.env)
    return evaluate_fn


def any_inside(value, wanted):
    """Does wanted hold for this value or for one in it: an element of a list or a pool, or what a case carries, such as
    (Some raster)?"""
    inside = value.payload if isinstance(value, Case) else value.places if isinstance(value, Pool) else value if isinstance(value, tuple) else ()
    return wanted(value) or any(any_inside(v, wanted) for v in inside)


def raster_inside(value):
    return any_inside(value, lambda v: isinstance(v, Raster))


def raster_built(name, values, call):
    """A raster in a field of a record or in the payload of a case: whether it fits the type there, the checker did
    not see (box raster-signatures); so does a list or a case there with one in it."""
    if any(raster_inside(v) for v in values):
        not_modelled('raster-signatures', f'{name} in Zeile {call.line} mit einem Raster')


FORMS['append'] = no_raster_among(FORMS['append'])
FORMS['fn'] = fn_over_rasters(FORMS['fn'])
BUILDING.append(raster_built)
```

Der Delegate von `generate` ist ein GPU-Körper, ebenso der Körper eines Operators, den ein Aufruf über einen Wert der GPU liftet ([[GPU-05]]). Steht als Delegate ein Name, den ein `let` an einen `fn` bindet, ist dessen Körper der GPU-Körper; eine Liste liest er dort, wenn ihre Länge feststeht ([[GPU-41]]):

```fuga clean value=2x1[3.0;3.0] size=2x1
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
def delegate_of(node, facts):
    """The fn a generate computes with: as written, or what its name stands for."""
    return behind_names(node.items[2], facts)


def takes_raster(defop):
    """Has the defop a parameter of type Texture or Volume? Then a call does not lift it (RASTER-31)."""
    return any(is_call(p.items[1]) and text_of(p.items[1].items[0]) in ('Texture', 'Volume') for p in typed_params(defop))


def raster_bodies(facts):
    """The delegates of generate, and the bodies of the defop a call lifts over a value on the GPU (GPU-05)."""
    return ([(delegate_of(n, facts).path, None, n.items[2].path) for n in facts.notes.get('generate', []) if len(n.items) > 2]
            + [(defop.path, call.line, call.path) for call, defop in operator_calls(facts)
               if any(isinstance(shown(a, facts), int) for a in call.items[1:]) and not takes_raster(defop)])


GPU_BODIES.append(raster_bodies)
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
    if not (isinstance(r, Raster) and isinstance(at, Vector) and len(at.components) == len(r.size)
            and all(is_int(i) for i in at.components)):
        not_modelled('raster-signatures', f'texel in Zeile {node.line} an {show_value(at)}')
    return Raster((), (texel_at(r, at.components, edge_of(options, node), run),))


EDGES = {}                # edge rule -> function(index, number of texels) giving the index read, None for the neutral value
GPU_FORMS['texel'] = GPU_FORMS['sample'] = lambda node, facts, seen: 0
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

![[RASTER-80]]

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

![[RASTER-78]]

![[NR-106]]

## Ausgänge von `main`

![[NR-204]]

```python
def off_raster(value):
    """A value on the GPU that is no raster: one without a dimension, or a pool there."""
    return isinstance(value, Raster) and not value.size or isinstance(value, Pool) and value.gpu


def sent_from_the_gpu(original):
    def evaluate_send(node, env, run):
        given = original(node, env, run)
        if any_inside(run.effects[-1][1], off_raster):
            open_question('NR-204', f'send in Zeile {node.line} schickt einen Wert, der auf der GPU liegt')
        return given
    return evaluate_send


FORMS['send'] = sent_from_the_gpu(FORMS['send'])
```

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
> Die Typen der Raster, des Parameters `p` von `generate` und der Vektoren, die er hält (die übrigen kennt er, [[LIB-30]]), und die Signaturen der Formen dieses Kapitels und von [[66-gpu]], etwa `generate`, `rel`, `vox`, `texel`, `sample`, `select`, `size-of` und `readback`, kennt der Prüfer der Typen ([[54-types]]) nicht: Für ihn hat ein solcher Wert einen Typ, der zu jedem passt, und was davon abhängt, prüft er nicht weiter, wie bei einem Loch ([[TYPE-07]]); anders als an einem Loch rechnet das Programm weiter. Wo ein Argument einer dieser Formen nicht passt, hält das Modell an. Es hält auch an, wo es nicht sagen kann, ob ein Raster zu dem Typ passt, den ein anderer Wert dort haben muss, und dann auch neben einem Befund, dessen es sicher ist: in den Zweigen eines `if` oder eines `match`, unter den Elementen einer Liste und zwischen dem Startwert eines `prev` und dem, was es in die Zelle schreibt, wo dort ein Raster steht, auch eines ohne Dimension außerhalb eines GPU-Körpers, das der Text als Raster zeigt ([[66-gpu]]) oder das am Ende den Typ eines Rasters hat, außer der Text zeigt dort lauter Raster derselben Dimension mit Texeln derselben Art; und beim Rechnen, wo ein Wert ankommt, den ein Typ verböte: an einem Operator Werte verschiedener Art oder eine, auf der er nicht rechnet ([[20-expressions]]), als Bedingung etwas anderes als ein `Bool`, ein Feldpfad auf einen Wert ohne dieses Feld, ein Muster an einem Wert, der kein Fall ist ([[58-match]]), als Texel etwas anderes als eine Zahl oder ein `Bool` ([[RASTER-09]]), an einem `defop`, das es liftet, ein Texel, das nicht den Typ seines Parameters hat, und an einem, das es nicht liftet, ein Raster ([[RASTER-31]]), ein Raster als Argument eines `fn`, den der Text aufruft, als Feld eines Records oder als Nutzlast eines Falls, ein Raster in einem Pool oder nach `append` in einer Liste neben einem Element, das kein Raster derselben Größe mit Texeln derselben Art ist, als `:capacity` eines Pools etwas anderes als ein `Int`, ein Aufruf eines Werts, der keine Funktion ist, ein `readback`, dessen Wert eine andere Art hat als sein Startwert ([[GPU-53]]), ein Raster als Sammlung eines `for-each` oder eines Aggregats ([[EACH-05]], [[COLL-46]]), an `dot`, `length`, `distance` und `normalize` etwas anderes als ein Vektor ([[LIB-36]]), an `or-else` etwas anderes als eine `Option` ([[LIB-45]]), an `sum` und `mean` Elemente verschiedener Art, wo eines ein Vektor oder eine Farbe ist ([[COLL-71]]), an `sum` keine Elemente, wo der Prüfer ihren Typ nicht sieht ([[COLL-72]]), und an einer Methode, deren Instanz am Typ hängt ([[RASTER-32]]); über einem Wert auf der GPU an `hash`, `hash-float`, `random`, `random2`, `random3`, `id-of` und `new-id`, die ihn nicht als seinen Texel nehmen, auch nicht im GPU-Körper ([[75-identity]]); und wo ein `for-each` über einen Pool Elemente gibt, deren Typ davon abhängt ([[EACH-03]]).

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

Ein Wert auf der GPU ist ein Raster ohne Dimension ([[RASTER-03]]). Neben einem Wert der CPU hält das Modell auch an ihm an, auch in der Zelle eines `prev`: Ob der Startwert `0.0` auf die GPU geht, sagt der Text nicht:

```fuga clean open=raster-signatures size=2x1
(let [a (generate (rel 1.0) (fn [p] 0.5))
      m (+ (prev m 0.0) (mean a :else 0.0))]
  m)
```

```fuga clean open=raster-signatures size=2x1
(let [a (generate (rel 1.0) (fn [p] 0.5))]
  (if true (mean a :else 0.0) 0.0))
```

Neben einem zweiten Wert auf der GPU rechnet es, wenn der Text für beide dieselbe Art zeigt. Die Art eines Aggregats ist die der Texel, die von `count` ist `Int`:

```fuga clean value=gpu[1.0],gpu[1.5],gpu[2.0] size=2x1
(let [a (generate (rel 1.0) (fn [p] 0.5))
      m (+ (prev m (mean a :else 0.0)) (mean a :else 0.0))]
  m)
```

```fuga clean value=gpu[1.0] size=2x1
(let [a (generate (rel 1.0) (fn [p] 0.5))]
  (if true (sum a) (mean a :else 0.0)))
```

```fuga clean open=raster-signatures size=2x1
(let [a (generate (rel 1.0) (fn [p] 0.5))]
  (if true (sum a) (sum (generate (rel 1.0) (fn [p] 1)))))
```

```fuga clean value=gpu[0] size=2x1
(let [a (generate (rel 1.0) (fn [p] 1))
      ps (pool Int :capacity 2)]
  (if true (count ps) (sum a)))
```

Die Art zeigt der Text auch an einem Pool, an dem, was `append` und `filter` daraus machen, und an einem Texel:

```fuga clean value=gpu[2.0]
(let [ps (pool Float :capacity 2 :init (fn [i] 1.0))]
  (if true (sum (filter ps (fn [x] true))) (sum ps)))
```

```fuga clean value=gpu[1.0]
(let [r (generate (vox 2 1 1) (fn [p] 1.0))]
  (if true (texel r (ivec3 0 0 0)) (sum r)))
```

In einem GPU-Körper liegt jeder Wert auf der GPU, auch die `0.0`:

```fuga clean value=2x1[0.5;0.0] size=2x1
(let [a (generate (rel 1.0) (fn [p] 0.5))]
  (generate (rel 1.0) (fn [p] (if (< p.uv.x 0.5) (mean a :else 0.0) 0.0))))
```

Ebenso in einer Funktion, die nur ein GPU-Körper aufruft ([[GPU-05]]); ruft auch die CPU sie auf, hält das Modell an:

```fuga clean value=2x1x1[0;0]
(let [ps (pool Int :capacity 2)
      f (fn [x] (if x (count ps) 0))]
  (generate (vox 2 1 1) (fn [p] (f true))))
```

```fuga clean open=raster-signatures
(let [ps (pool Int :capacity 2)
      f (fn [x] (if x (count ps) 0))
      r (generate (vox 2 1 1) (fn [p] (f true)))]
  (f true))
```

Der Prüfer folgt der Funktion dabei über weitere Namen, ein `let`, das sie ergibt, und den Parameter eines `defop`:

```fuga clean value=2x1x1[0;0]
(let [ps (pool Int :capacity 2)
      f (let [] (fn [x] (if x (count ps) 0)))
      g f]
  (generate (vox 2 1 1) (fn [p] (g true))))
```

```fuga clean value=2x1x1[0;0]
(defop zeichne [(g (Fn [Bool] Int))] -> Int
  (generate (vox 2 1 1) (fn [p] (g true))))
(let [ps (pool Int :capacity 2)]
  (zeichne (fn [x] (if x (count ps) 0))))
```

```fuga clean open=raster-signatures
(defop nimm [(g (Fn [Bool] Int))] -> Int (g true))
(let [ps (pool Int :capacity 2)]
  (nimm (fn [x] (if x (count ps) 0))))
```

Ist dieselbe Funktion der Delegate von `generate` und ruft auch die CPU sie auf, hält es ebenso an; ein Operator auf der CPU, dem sie gegeben ist, ruft sie dort auf ([[FN-23]]):

```fuga clean value=2x1x1[0;0]
(let [ps (pool Int :capacity 2)
      f (fn [p] (if true (count ps) 0))]
  (generate (vox 2 1 1) f))
```

```fuga clean open=raster-signatures
(let [ps (pool Int :capacity 2)
      f (fn [p] (if true (count ps) 0))
      r (generate (vox 2 1 1) f)]
  (f 1))
```

```fuga clean open=raster-signatures
(let [ps (pool Int :capacity 2)]
  (fold 0 [1 2] (fn [acc x] (if true x (count ps)))))
```

Ebenso im Körper eines `defop`: Hebt sein Aufruf ihn über einen Wert der GPU, rechnet er dort ([[RASTER-31]]), auch wenn sein bloßer Name die Funktion ist; sonst hält das Modell an:

```fuga clean value=gpu[2.0]
(defop d [(x Float)] -> Float
  (if (< x 3.0) (sum (generate (vox 2 1 1) (fn [p] 1.0))) 0.0))
(d (sum (generate (vox 2 1 1) (fn [p] 1.0))))
```

```fuga clean value=2x1x1[2.0;2.0]
(defop d [] -> Float (if true (sum (generate (vox 2 1 1) (fn [p] 1.0))) 0.0))
(generate (vox 2 1 1) (fn [p] (let [e d] (e))))
```

```fuga clean open=raster-signatures
(defop d [(x Float)] -> Float
  (if (< x 3.0) (sum (generate (vox 2 1 1) (fn [p] 1.0))) 0.0))
(d 1.0)
```

```fuga clean open=raster-signatures
(defop d [] -> Float (if true (sum (generate (vox 2 1 1) (fn [p] 1.0))) 0.0))
(let [e d] (e))
```

Ruft eine Funktion sich selbst auf, zählt, wer sie sonst aufruft:

```fuga clean open=raster-signatures
(defop d [(n Int)] -> Int
  (if (< n 1) (count (pool Int :capacity 2)) (d (- n 1))))
(d 1)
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

Ein Raster aus `Vec2` neben einem aus `Vec3`, wie `draw` sie in einem Record geben kann ([[DRAW-38]]). Ihre Texel haben zwei Typen:

```fuga clean open=raster-signatures size=1x1
(defrecord Lage (a Vec2) (b Vec3))
(let [d (draw (mesh [(vec2 -1.0 1.0) (vec2 1.0 1.0) (vec2 -1.0 -1.0)]) :blend :replace :fragment (fn [f i] (Lage :a (vec2 1.0 0.0) :b (vec3 1.0 0.0 0.0))))]
  (append [d.a] [d.b]))
```

Zwei Raster einer Größe, deren Texel von einem Typ sind, stehen in einer Liste, auch wenn es Vektoren sind:

```fuga clean value=2 size=1x1
(defrecord Lage (a Vec2) (b Vec3))
(let [d (draw (mesh [(vec2 -1.0 1.0) (vec2 1.0 1.0) (vec2 -1.0 -1.0)]) :blend :replace :fragment (fn [f i] (Lage :a (vec2 1.0 0.0) :b (vec3 1.0 0.0 0.0))))]
  (count (append [d.a] [d.a])))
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
