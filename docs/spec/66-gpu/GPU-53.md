---
type: rule
id: GPU-53
title: "Ohne Echtzeit wartet readback auf seine Soll-Verzögerung"
status: decided
source: "E10, Readback"
decisions:
  - "[[ADR-0058]]"
---
# GPU-53 Ohne Echtzeit wartet readback auf seine Soll-Verzögerung

> Beim Rechnen ohne Echtzeit wartet Readback auf seine Soll-Verzögerung.

Der Satz aus E10, wörtlich ([[ADR-0058]], Z1.52). Das Modell rechnet ohne Echtzeit: Ein `readback` liefert, was `g` genau so viele Ticks davor gab, wie seine Verzögerung sagt ([[GPU-55]], [[GPU-57]]), und keine Frist wird verfehlt. `:delay 3`:

```fuga clean value=0.0,0.0,0.0,1.0 size=2x1
(let [t (+ (prev t 0.0) 1.0)]
  (readback (mean (generate (rel 1.0) (fn [p] t)) :else 0.0) 0.0 :delay 3))
```

## Modell

Ein `readback` hält in Zellen an seinem Ort, was `g` in den Ticks davor gab, je Tick eine, und seinen Startwert ([[GPU-59]]). Liest es einen Namen, ist die erste Zelle die dieses Namens, wie bei `prev` ([[PREV-02]]); sonst seine eigene.

```python
READBACK = 'readback'     # a cell of a readback: (place, READBACK) holds its start value, (place, (READBACK, k)) what g gave k ticks ago


def delay_of(node, options):
    """How many ticks back a readback reads: k under :delay k, else 1 (GPU-55, GPU-57)."""
    if options is None:
        not_modelled('signatures', f'readback in Zeile {node.line} mit einer Angabe, die kein Text nennt')
    if ':scale' in options:
        open_question('NR-81', f'readback in Zeile {node.line} mit :scale')
    return int(options[':delay'].text) if ':delay' in options else 1


@form('readback')
def eval_readback(node, env, run):
    g, start, options = readback_parts(node)
    k = delay_of(node, options)
    first = cell_of(node, env)                            # the cell of the name g reads, or of the readback itself
    if first[1] is None:
        run.fresh[first] = evaluate(g, env, run)
        back(run.fresh[first], node)
    kept = (node.path, READBACK)
    begin = run.cells[kept] if kept in run.cells else evaluate(start, env, run)
    run.fresh[kept] = begin
    cells = [first] + [(node.path, (READBACK, i)) for i in range(2, k + 1)]
    for newer, older in zip(cells, cells[1:]):
        if newer in run.cells:
            run.fresh[older] = run.cells[newer]
    return back(run.cells[cells[-1]], node) if cells[-1] in run.cells else begin
```
