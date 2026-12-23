---
type: rule
id: FADE-43
title: "Was bleibt und wie lange"
status: decided
decisions:
  - "[[ADR-0070]]"
---
# FADE-43 Was bleibt und wie lange

> Ein Element von `xs` steht darin mit `alive` wahr; ein Element, dessen Schlüssel fehlt, bleibt mit seinem letzten Wert und `alive` falsch, solange die Summe von `tick-dt` ab dem ersten Tick, in dem es fehlt, diesen eingeschlossen, kleiner als t Sekunden ist.

Aus F3, Karte 4 ([[ADR-0070]]). `xs` ist `[1 2]` in den Ticks 1 und 2 und danach `[2]`; mit `:for 0.06666667` ist das vier Ticks von `tick-dt` in `main`. Ab dem dritten Tick fehlt die 1 und steht hinten ([[FADE-45]]):

```fuga clean value=[1|1],[1|1],[1|0],[1|0],[1|0]
(let [t (+ (prev t 0) 1)
      xs (if (< t 3) [1 2] [2])]
  (for-each [r (retain xs :key (fn [x] x) :for 0.06666667)]
    (if r.alive 1 0)))
```

```fuga clean value=[1|2],[1|2],[2|1],[2|1],[2|1]
(let [t (+ (prev t 0) 1)
      xs (if (< t 3) [1 2] [2])]
  (for-each [r (retain xs :key (fn [x] x) :for 0.06666667)]
    r.value))
```

Kommt der Schlüssel wieder, ist das Element wieder da, mit `alive` wahr; sein Zustand in einem `for-each … :key` war nie weg. Hier fehlt die 1 nur im dritten Tick, und ihr Zähler läuft durch:

```fuga clean value=[1|1],[2|2],[3|3],[4|4],[5|5]
(let [t (+ (prev t 0) 1)
      xs (if (= t 3) [2] [1 2])]
  (for-each [r (retain xs :key (fn [x] x) :for 0.06666667) :key r.value]
    (let [n (+ (prev n 0) 1)] n)))
```

Ohne `retain` endet der Zustand der 1 im dritten Tick, und im vierten beginnt ihr Zähler neu ([[EACH-18]]):

```fuga clean value=[1|1],[2|2],[3],[1|4],[2|5]
(let [t (+ (prev t 0) 1)
      xs (if (= t 3) [2] [1 2])]
  (for-each [x xs :key x]
    (let [n (+ (prev n 0) 1)] n)))
```

In einer Island mit `:tick 4` und `:replicate :exact` ist `tick-dt` eine Viertelsekunde (ohne `:replicate :exact` höchstens 100 ms, [[ISLAND-28]]). Mit `:for 1.0` fehlt die 1 in den Ticks 3 bis 5 kürzer als eine Sekunde, im sechsten Tick eine Sekunde; dort fällt sie weg. Die Sitzung rechnet ohne den Prüfer:

```pycon
>>> island_values('(defisland licht :tick 4 :replicate :exact\n  (let [t (+ (prev t 0) 1)\n        xs (if (< t 3) [1 2] [2])]\n    (for-each [r (retain xs :key (fn [x] x) :for 1.0) :key r.value]\n      r.value)))', 'licht', 6)
[(1, 2), (1, 2), (2, 1), (2, 1), (2, 1), (2,)]
```

`retain` liest damit `tick-dt`, und es ist ein Eingang des Ticks der Island ([[ISLAND-35]]):

```pycon
>>> tick_inputs(read('(defisland a :tick 120 :out [(n Int :init 0)] (send (count (retain [1 2] :key (fn [x] x) :for 1.0)) -> n))\n(port a n)'))
{'a': ('tick-dt',), 'main': ('port a n',)}
```

Einen Wert auf der GPU sieht der Prüfer nicht (Kasten `raster-signatures` in [[67-rasters]]), und das Modell hält beim Rechnen an:

```fuga clean open=raster-signatures
(retain (mean (generate (vox 2 1 1) (fn [p] 0.5)) :else 0.0) :key (fn [x] x) :for 1.0)
```

```fuga clean open=raster-signatures
(retain [1 2] :key (mean (generate (vox 2 1 1) (fn [p] 0.5)) :else 0.0) :for 1.0)
```

```fuga clean open=raster-signatures
(retain [1 2] :key (fn [x] x) :for (mean (generate (vox 2 1 1) (fn [p] 0.5)) :else 0.0))
```

## Modell

`retain` hält am Ort seines Aufrufs je fehlendes Element seinen Schlüssel mit Rang, seinen letzten Wert, wie lange es fehlt (in Einheiten der Zeit der Show) und sein Gewicht ([[FADE-44]]). Endet die Zeit nicht im selben Tick wie das Gewicht, hält das Modell an [[NR-97]].

```python
@form('retain')
def eval_retain(node, env, run):
    xs = [x for _, x in members(evaluate(node.items[1], env, run), node)]
    named = {w.text: v for w, v in zip(node.items[2::2], node.items[3::2])}
    f, t = evaluate(named[':key'], env, run), evaluate(named[':for'], env, run)
    if not callable(f) or not isinstance(t, float):
        not_modelled('raster-signatures', f'retain in Zeile {node.line} mit :key {show_value(f)} und :for {show_value(t)}')
    keys = [f([x], run, node) for x in xs]
    idents = list(zip(keys, ranked(keys)))                                         # FADE-47
    dt, (num, den) = tick_dt(node.path, run), t.as_integer_ratio()
    kept = [(ident, x, 0, 1.0) for ident, x in zip(idents, xs)]
    gone = []
    for ident, x, missing, w in run.cells.get((node.path, 'retain'), ()):
        if ident in idents:
            continue
        if t <= 0.0:
            open_question('NR-97', f'retain in Zeile {node.line} mit :for {t}')
        missing, w = missing + dt, apply_operator('-', [w, apply_operator('/', [seconds(dt), t])])     # FADE-44
        if (missing * den < num * SECOND) != (w > 0.0):
            open_question('NR-97', f'retain in Zeile {node.line}: Zeit und Gewicht enden nicht im selben Tick')
        if w > 0.0:
            gone.append((ident, x, missing, w))
    entries = kept + sorted(gone, key=lambda e: -e[2])                              # FADE-45
    run.fresh[(node.path, 'retain')] = tuple(entries)
    return Items([Record('Retained', (('value', x), ('alive', missing == 0), ('weight', w))) for ident, x, missing, w in entries])
```
