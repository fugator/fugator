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

Ein Wert auf der GPU ist keine Liste und kein Wert der CPU ([[GPU-82]]):

```fuga finding=E-TYP-07@1
(retain (mean (generate (vox 2 1 1) (fn [p] 0.5)) :else 0.0) :key (fn [x] x) :for 1.0)
```

```fuga finding=E-TYP-09@1
(retain [1 2] :key (mean (generate (vox 2 1 1) (fn [p] 0.5)) :else 0.0) :for 1.0)
```

```fuga finding=E-TYP-09@1
(retain [1 2] :key (fn [x] x) :for (mean (generate (vox 2 1 1) (fn [p] 0.5)) :else 0.0))
```

Sein letzter Wert ist der letzte endliche ([[STATE-45]]). In Tick 2 steht der Gast bei NaN, danach ist er weg:

```fuga clean value=[1.0],[NaN],[1.0],[1.0]
(defrecord Gast (nr Int) (x Float))
(let [t (+ (prev t 0) 1)
      gaeste (if (< t 3) [(Gast :nr 7 :x (if (= t 2) (/ 0.0 0.0) 1.0))] (list Gast))]
  (for-each [r (retain gaeste :key (fn [g] g.nr) :for 0.06666667)] r.value.x))
```

## Modell

`retain` hält am Ort seines Aufrufs je fehlendes Element seinen Schlüssel mit Rang, seinen letzten Wert, wie lange es fehlt (in Einheiten der Zeit der Show) und sein Gewicht ([[FADE-44]]). Wann es wegfällt, sagt allein die Zeit ([[FADE-50]]), und ein Gewicht rechnet es nur für ein Element, das bleibt; darum teilt es nie durch null, auch wenn t höchstens 0 ist.

```python
def time_over(units, t):
    """Are so many units at least t seconds? Exactly, with the Float t as it is. NaN counts as 0.0 (STATE-42), and an
    infinite time is never over."""
    if not math.isfinite(t):
        return t != math.inf
    num, den = t.as_integer_ratio()
    return units * den >= num * SECOND


@form('retain')
def eval_retain(node, env, run):
    xs = [x for _, x in members(evaluate(node.items[1], env, run), node)]
    named = {w.text: v for w, v in zip(node.items[2::2], node.items[3::2])}
    f, t = evaluate(named[':key'], env, run), evaluate(named[':for'], env, run)
    keys = [f([x], run, node) for x in xs]
    idents = list(zip(keys, ranked(keys)))                                         # FADE-47
    time = lapse(node.path, run)
    before, gone = run.cells.get((node.path, 'retain'), ()), []
    old = {ident: x for ident, x, missing, w in before}
    kept = [(ident, into_cell(x, old.get(ident), run), 0, 1.0) for ident, x in zip(idents, xs)]     # STATE-45
    for ident, x, missing, w in before:
        more = time.whole if missing else time.beat                                 # LAG-15
        missing += more
        if ident not in idents and not time_over(missing, t):                        # the time alone decides (FADE-50): t is above 0 here
            w = apply_operator('-', [w, apply_operator('/', [seconds(more), t])])   # FADE-44
            gone.append((ident, x, missing, max(w, 0.0)))                           # FADE-51
    entries = kept + sorted(gone, key=lambda e: -e[2])                              # FADE-45
    run.fresh[(node.path, 'retain')] = tuple(entries)
    values = xs + [from_cell(x) for ident, x, missing, w in entries[len(xs):]]
    return Items([Record('Retained', (('value', x), ('alive', missing == 0), ('weight', w))) for x, (ident, _, missing, w) in zip(values, entries)])
```
