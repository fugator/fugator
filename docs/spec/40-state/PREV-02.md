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

## Modell

Was ein `prev` gibt, ist gespeichert (`STORING` in [[40-state]]), und der Tick merkt es sich, damit er am Ende prüfen kann, ob die Zelle die Art ihrer Zahl wechselt ([[TICK-01]], [[NUM-05]]).

```python
def cell_of(node, env):
    """The cell a prev reads: (place, name); without a name the cell belongs to the prev itself."""
    target = node.items[1]
    if is_name(target) and target.text in env.places:
        return env.places[target.text], target.text
    return node.path, None


@form('prev')
def eval_prev(node, env, run):
    target, start = node.items[1:]
    cell = cell_of(node, env)
    if cell[1] is None:                                   # no name: this prev keeps the value itself
        run.fresh[cell] = evaluate(target, env, run)
    value = run.cells[cell] if cell in run.cells else evaluate(start, env, run)
    for keep in STORING:
        value = keep(value)
    run.reads.append((cell, value))
    return value
```
