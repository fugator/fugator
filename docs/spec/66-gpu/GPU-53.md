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

Ein `readback` hält in Zellen an seinem Ort, was `g` in den Ticks davor gab, je Tick eine, und seinen Startwert ([[GPU-59]]). Daneben hält es die Zahl hinter `:scale`; ist sie nicht mehr die aus dem Tick des Bildes, hält das Modell an der Frage an, welche gilt ([[NR-202]]). Liest es einen Namen, als bloßen Namen oder über einen Feldpfad ([[LET-07]]), ist die erste Zelle die dieses Namens, wie bei `prev` ([[PREV-02]]), und hinter einem Feldpfad liest es aus ihr die Felder; sonst seine eigene. So rechnet ein `readback`, das über einen Feldpfad nach vorn blickt, ihn nicht dort, wo es steht. Einen Record, dessen Feld einen Raster hält, kennt das Modell noch nicht (Kasten `raster-signatures` in [[67-rasters]]); solange zeigt kein Beispiel, dass `readback` aus der Zelle die Felder liest, denn ein Wert der CPU hält beim Zurücklesen am selben Kasten, der Record wie sein Feld ([[GPU-51]]):

```fuga clean open=raster-signatures size=2x1
(defrecord R (id Int) (m Float))
(let [h (readback s.m 0.5)
      s (R :id 1 :m (mean (generate (rel 1.0) (fn [p] 1.0)) :else 0.0))]
  h)
```

```python
READBACK = 'readback'     # a cell of a readback: (place, READBACK) holds its start value, (place, (READBACK, k)) what g gave k ticks ago,
                          # (place, (READBACK, ':scale', k)) the number behind :scale k ticks ago (NR-202)


def delay_of(options):
    """How many ticks back a readback reads: k under :delay k, else 1 (GPU-55, GPU-57). At any other option the checker
    has stopped already (scan_readback)."""
    return int(options[':delay'].text) if ':delay' in options else 1


@form('readback')
def eval_readback(node, env, run):
    g, start, options = readback_parts(node)
    k, scale = delay_of(options), evaluate(options[':scale'], env, run) if ':scale' in options else None
    first = cell_of(node, env)                            # the cell of the name g reads, or of the readback itself
    if first[1] is None:
        run.fresh[first] = evaluate(g, env, run)
        back(run.fresh[first], node, scale)
    kept = (node.path, READBACK)
    begin = run.cells[kept] if kept in run.cells else evaluate(start, env, run)
    run.fresh[kept] = begin
    cells = [first] + [(node.path, (READBACK, i)) for i in range(2, k + 1)]
    scales = [(node.path, (READBACK, ':scale', i)) for i in range(1, k + 1)]
    run.fresh[scales[0]] = scale
    for newer, older in list(zip(cells, cells[1:])) + list(zip(scales, scales[1:])):
        if newer in run.cells:
            run.fresh[older] = run.cells[newer]
    if cells[-1] not in run.cells:
        return begin
    if run.cells.get(scales[-1], scale) != scale:
        open_question('NR-202', f':scale in Zeile {node.line} ist {show_value(scale)}, im Tick des Bildes war es '
                                f'{show_value(run.cells[scales[-1]])}')
    value = back(read_from_cell(node, first, run.cells[cells[-1]]), node, scale)
    one_kind(f'readback in Zeile {node.line}', (value, begin), ())     # the start value gives the type (66-gpu)
    return value
```
