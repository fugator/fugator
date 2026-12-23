---
type: chapter
title: "Werte und Rechnungen auf der GPU"
status: draft
date: 2026-12-14
needs:
  - "[[62-effects]]"
  - "[[64-collections]]"
---
# Werte und Rechnungen auf der GPU

Das Kapitel bringt die Regeln des Pakets Raster und GPU ([[ADR-0058]]) dazu, wo ein Wert liegt und wo gerechnet wird (W7, kern 6.3, kern 9.2 und 9.4): welche Werte auf der GPU liegen, welche Stellen GPU-Körper sind, was dort nicht geht, wie Schleifen dort begrenzt sind und wie ein Wert mit `readback` zurück auf die CPU kommt. Was ein Raster ist, wie `generate` rechnet, wie geliftet wird und was Größen, Randregeln, Formate und `sample` sind, steht in [[67-rasters]].

## Werte auf der GPU

Ein Raster ist im Modell seine Größe und seine Texel in Zeilenfolge ([[RASTER-55]]): in einer Zeile nach steigendem `x`, die Zeilen nach steigendem `y`, in einem Volumen die Schichten nach steigendem `z`. Ein Raster mit null Dimensionen, ein Wert auf der GPU, hat genau einen Texel. In den Beispielen steht vor den Texeln die Größe, Breite mal Höhe und, bei einem Volumen, Tiefe; zwischen zwei Texeln einer Zeile steht `;`, zwischen zwei Zeilen `|` und zwischen zwei Schichten `||`. Das Raster `[1.0 2.0 | 3.0 4.0]` aus dem Dokument des Pakets steht so als `2x2[1.0;2.0|3.0;4.0]`, ein Wert auf der GPU als `gpu[2.5]`, ein Pool auf der GPU als `gpu<1|_|3>` ([[48-for-each]]). Ein Leerzeichen trennt dort die Ticks; deshalb steht keines darin.

```python
from dataclasses import dataclass


@dataclass(frozen=True)
class Raster:
    """A raster: its size, () for a value on the GPU with no dimension, (w, h) for a texture, (w, h, d) for a volume;
    its texels in the order of the rows (RASTER-55)."""
    size: tuple
    texels: tuple

    def __str__(self):
        if not self.size:
            return f'gpu[{show_value(self.texels[0])}]'
        return 'x'.join(str(n) for n in self.size) + '[' + in_rows(self.texels, self.size) + ']'


def in_rows(texels, size):
    """The texels as the examples write them: ; between two of a row, | between two rows, || between two layers."""
    if len(size) == 1:
        return ';'.join(show_value(t) for t in texels)
    step = len(texels) // size[-1]
    return ('|' * (len(size) - 1)).join(in_rows(texels[i:i + step], size[:-1]) for i in range(0, len(texels), step))
```

![[GPU-01]]

![[GPU-02]]

![[GPU-03]]

![[GPU-04]]

![[GPU-70]]

![[GPU-71]]

![[GPU-72]]

![[GPU-73]]

## Was der Text über einen Wert auf der GPU zeigt

Für viele Regeln muss der Prüfer wissen, ob an einer Stelle ein Raster steht oder ein Pool auf der GPU, bevor das Programm läuft. Er sieht es, wo der Text es zeigt: an den Formen, die ein Raster liefern ([[67-rasters]]), an einem Pool ohne `:domain :cpu` und an `filter`, `append` und `for-each` über ihn ([[64-collections]]), an einem Aggregat über ein Raster oder einen Pool auf der GPU, an einem Texel-Operator, der ein Raster bekommt, an `prev` durch seinen Startwert, an einem `if`, dessen Zweige dasselbe zeigen, am Körper eines `let` und an einem Namen, den ein `let` an so etwas bindet. Einen Namen, den ein Delegate von `fold` oder einer `iterate`-Form an den bisherigen Wert bindet, sieht er wie den Startwert. Wo der Text es nicht zeigt, etwa an einem Parameter, meldet er nichts; kommt dort beim Rechnen ein Raster an, wo keines stehen darf, sagen die Typen, was gilt, und das Modell hält an (Kasten `raster-signatures` in [[67-rasters]]).

Die Beispiele zeigen es an einer Bedingung, die ein Raster ist ([[GPU-30]]): durch `prev`, durch ein `if`, dessen Zweige beide Raster derselben Dimension sind, durch den Körper eines `let`, durch `not` und durch einen Operator, den das Programm definiert:

```fuga finding=E-LIFT-01@1 size=2x1
(let [s (prev s (generate (rel 1.0) (fn [p] true)))] (if s 1.0 2.0))
```

```fuga finding=E-LIFT-01@1 size=2x1
(if (if true (generate (rel 1.0) (fn [p] true)) (generate (rel 1.0) (fn [p] false))) 1.0 2.0)
```

```fuga finding=E-LIFT-01@1 size=2x1
(if (let [a 1] (not (generate (rel 1.0) (fn [p] true)))) 1.0 2.0)
```

```fuga finding=E-LIFT-01@2 size=2x1
(defop f [(x Bool)] -> Bool (not x))
(if (f (generate (rel 1.0) (fn [p] true))) 1.0 2.0)
```

Zeigen die Zweige eines `if` Verschiedenes, sieht der Prüfer kein Raster; beim Rechnen ist die Bedingung dann ein Raster, und das Modell hält an:

```fuga finding=E-TYP-09@1 size=2x1
(if (if true (generate (rel 1.0) (fn [p] true)) (generate (vox 2 1 1) (fn [p] true))) 1.0 2.0)
```

Im Delegate von `iterate` zeigt der bisherige Wert, was der Startwert zeigt; der zweite Parameter, die Nummer des Schritts, zeigt nichts:

```fuga finding=E-LIFT-01@1 size=2x1
(iterate (generate (rel 1.0) (fn [p] true)) 2 (fn [t i] (if t t t)))
```

```fuga clean value=2x1[false;false] size=2x1
(iterate (generate (rel 1.0) (fn [p] true)) 2 (fn [t i] (if (< i 1) (not t) t)))
```

Der Parameter eines `fn`, der in keiner Schleife steht, zeigt nichts; hier ist der `fn` der Wert von `main`, und das ist `E-FUNKTION-02` ([[FN-32]]), ohne einen Befund dieses Kapitels:

```fuga finding=E-FUNKTION-02@1
(fn [t] (if t 1.0 2.0))
```

```python
def shown(node, facts):
    """What the type shows of a value on the GPU: the number of its dimensions, 0, 2 or 3, for a raster; 'pool' for a
    pool on the GPU; None for anything else."""
    typ = final_type(node, typing(facts))
    if shape(typ):
        return dict(zip(RASTERS, (0, 2, 3)))[typ.name]
    return 'pool' if getattr(typ, 'name', '') == 'Pool' and collection_kind(node, facts) == 'gpu-pool' else None


def shows_raster(node, facts):
    """Is this a texture or a volume?"""
    return shown(node, facts) in (2, 3)
```

## GPU-Körper

![[GPU-05]]

Ein GPU-Körper rechnet, was in ihm steht, und was er aufruft: den Körper eines `defop` und eines `fn`, dessen Namen ein `let` bindet. Was dort nicht geht, meldet der Prüfer am Aufruf im GPU-Körper ([[GPU-23]], [[GPU-25]]); was im GPU-Körper selbst steht, an seiner Stelle. Der Prüfer sammelt deshalb zu jedem GPU-Körper die Körper, die er erreicht, jeden mit der Zeile des Aufrufs, über den er ihn erreicht.

```python
GPU_BODIES = []           # functions(facts) giving the expressions that are the body of a GPU body, each a body or the fn that has it, or its name (chapter 67)


def bodies_written(facts):
    """The places of the GPU bodies as the text writes them."""
    return [node.path for hook in GPU_BODIES for node in hook(facts)]


def gpu_bodies(facts):
    """The GPU bodies and what a call in one reaches: (the place of a body, the line of the call in a GPU body through
    which it is reached, None in a GPU body itself). A call that lifts a defop computes its body per texel (GPU-05)."""
    found = [(node if is_name(fn) else fn).path for hook in GPU_BODIES for node in hook(facts)
             for fn in [is_name(node) and bound_expression(node, facts) or node]]
    found = [(place, None) for place in found] + [(defop.path, call.line) for call, defop in operator_calls(facts) if lifts(call, facts)]
    todo = list(found)
    while todo:
        place, line = todo.pop()
        for callee, at in called_from(place, facts):
            entry = (callee, line or at)
            if entry not in found:
                found.append(entry)
                todo.append(entry)
    return found


def lifts(call, facts):
    """Is this call lifted over a raster, a value on the GPU too (RASTER-30)?"""
    return shape(final_type(call, typing(facts))) and any(node.path == call.path for node, items in typing(facts).lifts)


def functions(facts):
    """The defops, and the fns whose name a let binds, each with that name."""
    return [(node, owner) for node, owner in facts.notes.get('defops', []) + facts.notes.get('fns', []) if owner is not None]


def used(owner, facts):
    """Where a function is called, or handed on by its bare name (FN-16). A let that only gives it another name does neither:
    there it is where the other name is used."""
    names = {let_parts(node_at(facts, b.place))[1][b.index].path: b for b in facts.bindings if bound_by_let(b, facts)}
    places = []
    for use in facts.uses:
        if use.binding is owner and use.path in names:
            places += used(names[use.path], facts)
        elif use.binding is owner:
            call = node_at(facts, use.path[:-1])
            places.append(call if is_call(call) and call.items[0].path == use.path else node_at(facts, use.path))
    return places


def called_from(place, facts):
    """The bodies of functions a call or a name at this place reaches, each with the line of that call or name."""
    return [(function.path, node.line) for function, owner in functions(facts) for node in used(owner, facts) if lies_in(node.path, place)]


def calls_of(facts, wanted):
    """Every call whose head the function accepts (built_in), in the order of the text."""
    found, todo = [], list(facts.top)
    while todo:
        node = todo.pop()
        if isinstance(node, Seq):
            todo += node.items
            if built_in(node, facts) is not None and wanted(built_in(node, facts)):
                found.append(node)
    return sorted(found, key=lambda n: n.path)


def reported(node, bodies):
    """The lines at which what stands at this node in a GPU body is reported: its own line, or the line of each call that reaches it."""
    return sorted({node.line if line is None else line for place, line in bodies if lies_in(node.path, place)})


def on_top(node, facts):
    """Does what stands at this node compute on the top level, outside every GPU body (GPU-07)? In the body of a defop,
    of a fn whose name a let binds and of a method each call says it (GPU-71)."""
    written, todo, seen = bodies_written(facts), [node.path], []
    while todo:
        place = todo.pop()
        if any(lies_in(place, body) for body in written):
            continue
        uses = named_from(place, facts)
        if uses is None:
            return True
        todo += [use for use in uses if use not in seen]
        seen += uses
    return False


def named_from(place, facts):
    """Where the body in which this place lies is called or named, a call that lifts it aside; None on the top level."""
    named = [(node.path, owner) for node, owner in functions(facts)]
    named += [(m.path, b) for node in facts.notes.get('instance-forms', []) for m in node.items[3:]
              for i in facts.notes.get('interfaces', []) if i.items[1].text == node.items[1].text
              for b in facts.bindings if b.place == i.path and b.name == m.items[0].text]
    inside = [(path, b) for path, b in named if lies_in(place, path)]
    if not inside:
        return None
    path, owner = max(inside, key=lambda entry: len(entry[0]))
    return [node.path for node in used(owner, facts) if not lifts(node, facts)]


def pool_bodies(facts):
    """The body of a for-each over a pool on the GPU is a GPU body (GPU-05)."""
    return [b for node in facts.notes.get('for-eachs', []) if kinds_in(node, facts)[0] == 'gpu-pool' for b in each_parts(node)[2]]


GPU_BODIES.append(pool_bodies)
IN_GPU_BODY.append(lambda node, facts: any(lies_in(node.path, body) for body in bodies_written(facts)))
```

![[GPU-06]]

![[GPU-07]]

## Was der Compiler tut und was nie

![[GPU-08]]

![[GPU-09]]

![[GPU-10]]

![[GPU-11]]

![[GPU-12]]

![[GPU-13]]

![[GPU-14]]

![[GPU-15]]

## Dieselbe Rechnung

![[GPU-16]]

Wie weit eine Rechnung auf der GPU von dieser Bedeutung abweichen darf, sagt die Annahme [[AN-03]] in [[80-guarantees]].

![[NR-100]]

![[GPU-17]]

## Was in einem GPU-Körper nicht scheitert

![[GPU-18]]

![[GPU-19]]

![[GPU-20]]

## Die Zusage `:gpu` und der Weg durch Aufrufe

![[GPU-21]]

![[GPU-22]]

![[GPU-23]]

![[GPU-24]]

![[GPU-25]]

## Was auf der GPU nicht geht (kern 9.2)

„Jede Zeile ist ein Fehler an der Stelle, die es verlangt, mit dem Ausweg in der Meldung (W7).“ Jede der sechzehn Zeilen ist eine Regel, mit dem Code, den das Dokument des Pakets ihr gibt; den Ausweg nennt die Meldung. Das Modell prüft Code und Zeile, den Text der Meldung nicht ([[GPU-10]]).

![[GPU-26]]

![[GPU-27]]

![[GPU-28]]

![[GPU-29]]

![[GPU-30]]

![[GPU-31]]

![[GPU-32]]

![[GPU-33]]

![[GPU-34]]

![[GPU-35]]

![[GPU-36]]

![[GPU-37]]

![[GPU-38]]

![[GPU-39]]

![[GPU-40]]

![[GPU-41]]

![[GPU-74]]

![[GPU-75]]

## Schleifen

![[GPU-42]]

![[NR-85]]

![[GPU-43]]

![[GPU-44]]

![[GPU-45]]

![[GPU-46]]

![[GPU-69]]

![[GPU-47]]

![[GPU-48]]

## `readback`

`(readback g start)` bringt einen Wert der GPU auf die CPU. Was nach `start` steht, sind seine Angaben: `:latest` allein, `:delay k` und `:scale s`. Auf `g` blickt es wie ein `prev` zurück: als bloßer Name oder Feldpfad auch nach vorn, und ein Kreis durch ein `readback` ist keiner ([[GPU-49]], [[LET-03]]). Für die Regeln über Zustand ist es ein `prev` über einem Ausdruck ohne Namen, mit seinem Startwert an derselben Stelle ([[GPU-54]], [[GPU-58]]); der Prüfer schreibt es deshalb auch so auf, mit seinem Kopf, damit [[PREV-01]] und [[PREV-05]] es auslassen. Eine Angabe, die keine dieser drei ist, oder `:latest` und `:delay` zusammen nennt kein Text; was dann gilt, sagen die Typen (Kasten `raster-signatures` in [[67-rasters]]):

```fuga clean open=raster-signatures size=2x1
(readback (mean (generate (rel 1.0) (fn [p] 1.0)) :else 0.0) 0.0 :offset 1)
```

```fuga clean open=raster-signatures size=2x1
(readback (mean (generate (rel 1.0) (fn [p] 1.0)) :else 0.0) 0.0 :latest :delay 2)
```

Dasselbe gilt für `:delay` ohne Zahl dahinter:

```fuga clean open=raster-signatures size=2x1
(readback (mean (generate (rel 1.0) (fn [p] 1.0)) :else 0.0) 0.0 :delay)
```

Ein `readback` ohne Wert hat nicht die Schreibweise seiner Form ([[FORM-01]]):

```fuga finding=E-FORM-03@1
(readback)
```

```python
def readback_parts(node):
    """(g, the start value or None, the options by name or None where they do not work out); :latest stands alone."""
    g, rest = node.items[1], list(node.items[2:])
    start = rest.pop(0) if rest and not is_keyword(rest[0]) else None
    options = {}
    while rest:
        word = rest.pop(0)
        if not is_keyword(word) or word.text in options or (word.text != ':latest' and not rest):
            return g, start, None
        options[word.text] = None if word.text == ':latest' else rest.pop(0)
    if set(options) - {':latest', ':delay', ':scale'} or {':latest', ':delay'} <= set(options):
        return g, start, None
    return g, start, options


@scanner('readback')
def scan_readback(node, scope, owner, facts):
    if len(node.items) < 2:
        facts.malformed.append((node.line, 'readback ohne Wert'))
        return apart(node, (), scope, owner, facts)
    g, start, options = readback_parts(node)
    if options is None:
        leave_open(facts, 'raster-signatures', f'readback in Zeile {node.line} mit einer Angabe, die kein Text nennt')
    elif ':scale' in options:
        leave_open(facts, 'NR-81', f'readback in Zeile {node.line} mit :scale')
    if is_name(g) or begins_with_name(g):                # it looks back like a prev (GPU-49)
        facts.uses.append(resolve(g, scope, owner, True))
    else:
        scan(g, scope, owner, facts)
    facts.note('readbacks', node)
    facts.note('prevs', PrevNote(node.line, node.path, None, start, False, 'readback'))    # state like a prev (GPU-54, GPU-58)
    for item in node.items[2:]:
        if not is_keyword(item):
            scan(item, scope, owner, facts)


@typer('readback')
def type_readback(node, t):
    """A readback of a (GpuValue T) with a start value of the type T is a T (GPU-76): it is a prev, and its start value
    alone gives it its type (PREV-07), a number literal without a point there an Int (PREV-08). What it gives for a
    texture, a volume or a pool, GPU-51 says."""
    g, start, _ = readback_parts(node)
    got = type_of(g, t)
    t.give_up(*[type_of(a, t) for a in node.items[2:] if a is not start])     # a keyword has the type Keyword (TYPE-19)
    if start is None:
        return ANY
    cell = type_of(start, t)
    for v in open_vars(cell):
        unify(v, INT if v.number else ANY, t.trail)

    def check():
        if shape(got) not in ('Texture', 'Volume') and seen(got, t).name != 'Pool':
            t.expect(Con('GpuValue', (cell,)), got, g, 'readback')
    t.known(got, check)
    return cell
```

Was `readback` liest, prüft der Prüfer wie jeden Ausdruck. Was im Typ des Startwerts offen bleibt, legt er nicht fest, denn der Wert der GPU könnte es tun, und den kennt er nicht; beim Rechnen hält das Modell an, weil der Wert eine andere Art hat als der Startwert ([[GPU-53]]):

```fuga finding=E-TYP-09@1
(readback (+ 1 true) 0.0)
```

```fuga finding=E-TYP-09@1 size=2x1 ticks=2
(readback (mean (generate (rel 1.0) (fn [p] 1.0)) :else 0.0) [] :latest)
```

Eine Zahl ohne Punkt als Startwert ist ein `Int` ([[PREV-08]]), und neben `0.5` passt sie nicht:

```fuga finding=E-TYP-09@1
(+ (readback 1 0) 0.5)
```

![[GPU-49]]

![[GPU-76]]

![[GPU-50]]

![[GPU-51]]

![[NR-78]]

![[GPU-52]]

![[GPU-53]]

![[GPU-54]]

![[GPU-55]]

![[GPU-56]]

![[GPU-57]]

![[GPU-58]]

![[GPU-59]]

![[GPU-60]]

![[NR-81]]

## Pools auf der GPU

![[GPU-61]]

![[GPU-62]]

![[GPU-63]]

## `:exact`

![[GPU-64]]

![[GPU-65]]

![[GPU-66]]

## Meldungen

![[GPU-67]]

![[GPU-68]]

## Kleine Programme

Was dieses Kapitel den kleinen Programmen des Treibers beisteuert (`{}` steht für einen Ausdruck), nach [[ADR-0061]] nur in Programmen bis 4 Knoten:

```small 4
(readback {} {})
```
