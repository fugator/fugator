---
type: rule
id: PREV-02
title: "Kontext"
status: decided
decisions:
  - "[[ADR-0002]]"
source: "kern 4.1 Nr. 2 (E5); die übrigen Fälle des Satzes (Parameter, `for-each`, Muster) kommen mit ihren Formen"
---
# PREV-02 Kontext

> Der Kontext eines Namens ist der Ort seiner Definition: `let`, wo es steht. Für einen Ausdruck ohne Namen ist es der Ort des `prev`.

```fuga clean value=1,2,3
(let [n (+ (prev n 0) 1)]
  n)
```

Zwei `let` an verschiedenen Orten haben zwei Zellen, auch wenn Name und Text gleich sind:

```fuga clean value=2,4,6
(+ (let [n (+ (prev n 0) 1)] n)
   (let [n (+ (prev n 0) 1)] n))
```

```fuga clean value=11,22,33
(+ (let [n (+ (prev n 0) 1)] n)
   (let [n (+ (prev n 0) 10)] n))
```

Ein Feldpfad verweist auf den Namen vor seinem ersten Punkt ([[LET-07]]); sein Kontext ist der Ort, an dem dieser Name definiert ist. `prev` liest also die Zelle des Namens und aus ihr die Felder. So liest ein Record ein eigenes Feld aus dem Tick davor:

```fuga clean value=1.0,2.0,3.0,4.0
(defrecord Dot (id Int) (x Float))
(let [s (Dot :id 1 :x (+ (prev s.x 0.0) 1.0))]
  s.x)
```

Im Zweig eines `if`, der nur in jedem zweiten Tick läuft, liest `(prev s.x 0)` die Zelle von `s`, die in jedem Tick läuft ([[PREV-03]]). Es gibt `s.x` aus dem Tick davor, nicht aus dem letzten Tick, in dem der Zweig lief:

```fuga clean value=-1,1,-1,3
(defrecord D (id Int) (x Int))
(let [t (+ (prev t 0) 1)
      s (D :id 1 :x t)
      a (if (= (mod t 2) 0) (prev s.x 0) -1)]
  a)
```

## Modell

```python
def cell_of(node, env):
    """The cell a prev reads: (place, name) of the name it looks back at, as a bare name or a field path (LET-07);
    without a name the cell belongs to the prev itself."""
    target = node.items[1]
    name = target.text.split('.')[0] if is_name(target) or begins_with_name(target) else None
    if name in env.places and not isinstance(target, OfLibrary):
        return env.places[name], name
    return node.path, None


def read_from_cell(node, cell, value, run):
    """What a prev reads from the value a cell held: from the cell of a name, behind a field path the fields after
    the name (LET-07); its own cell holds what the whole expression gave."""
    if cell[1] is not None:
        for f in node.items[1].text.split('.')[1:]:
            value = field_of(value, f, run)
    return value


@form('prev')
def eval_prev(node, env, run):
    target, start = node.items[1:]
    cell = cell_of(node, env)
    if cell[1] is None:                                   # no name: this prev keeps the value itself
        kept_in(cell, tried(evaluate, target, env, run), run)
    held = read_from_cell(node, cell, run.cells[cell], run) if cell in run.cells else None
    return from_cell(refilled(held, lambda: evaluate(start, env, run), run))
```
