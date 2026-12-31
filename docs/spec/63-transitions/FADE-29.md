---
type: rule
id: FADE-29
title: "`:time` ist ein Operator mit Zustand"
status: decided
source: "W9 Regel 3 (kern 1.2)"
decisions:
  - "[[ADR-0070]]"
---
# FADE-29 `:time` ist ein Operator mit Zustand

> `:time t` am `xfade` ist Kurzform für einen Operator der Bibliothek mit Zustand, der aus einem springenden Wert Gewichte macht (jedes Gewicht läuft mit 1/t auf 1, wenn gewählt, sonst auf 0; normiert).

Der vierte Satz von W9 Regel 3 ([[ADR-0070]], Z1.9); was der Operator im Einzelnen rechnet, sagen [[FADE-31]] bis [[FADE-36]]. In `main` mit 60 Ticks in der Sekunde ist `tick-dt` 1/60 s, in binary32 0.01666666753590107, und mit `:time 0.06666667` ist jeder Schritt genau 0.25, so wie mit `:time 1.0` in einer Island mit `:tick 4`. Im dritten Tick springt `l` auf `(Dunkel)`:

```fuga clean value=1.0,1.0,0.8125,0.625,0.4375,0.25
(defenum Look (Hell) (Dunkel))
(let [t (+ (prev t 0) 1)
      l (if (< t 3) (Hell) (Dunkel))]
  (xfade l :time 0.06666667 ((Hell) 1.0) ((Dunkel) 0.25)))
```

In einer Island mit `:tick 4` und `:replicate :exact` ist es dasselbe mit `:time 1.0` (ohne `:replicate :exact` ist `tick-dt` dort höchstens 100 ms, [[ISLAND-28]]); die Sitzung rechnet ohne den Prüfer:

```pycon
>>> island_values('(defenum Look (Hell) (Dunkel))\n(defisland licht :tick 4 :replicate :exact\n  (let [t (+ (prev t 0) 1)\n        l (if (< t 3) (Hell) (Dunkel))]\n    (xfade l :time 1.0 ((Hell) 1.0) ((Dunkel) 0.25))))', 'licht', 6)
[1.0, 1.0, 0.8125, 0.625, 0.4375, 0.25]
```

Der Operator liest `tick-dt`; es ist damit ein Eingang des Ticks der Island, in der er steht ([[ISLAND-35]]). Ohne `:time` liest `xfade` es nicht:

```pycon
>>> text = '''(defenum Look (Hell) (Dunkel))
... (defisland licht :tick 120 :out [(n Float :init 0.0)] (send (xfade (Hell) %s((Hell) 1.0) ((Dunkel) 0.25)) -> n))
... (port licht n)'''
>>> tick_inputs(read(text % ':time 1.0 ')), tick_inputs(read(text % ''))
({'licht': ('tick-dt',), 'main': ('port licht n',)}, {'licht': (), 'main': ('port licht n',)})
```

Der Wert hinter `:time` ist ein `Float`:

```fuga finding=E-TYP-09@4
(defenum Look (Hell) (Dunkel))
(let [t (+ (prev t 0) 1)
      l (if (< t 3) (Hell) (Dunkel))]
  (xfade l :time true ((Hell) 1.0) ((Dunkel) 0.25)))
```

`Option` ist ein Enum wie jedes andere ([[LIB-44]]):

```fuga clean value=1.0,1.0,0.0
(let [t (+ (prev t 0) 1)]
  (xfade (if (< t 3) (Some 1.0) (None)) :time 0.01 ((Some x) x) ((None) 0.0)))
```

Wie der Operator heißt, sagt erst die Bibliothek (NM).

## Modell

Der Operator hält am Ort des `xfade` je Fall den letzten Wert und sein Gewicht, ungeteilt ([[FADE-33]], [[FADE-35]]). `xfade` bekommt die Gewichte geteilt durch ihre Summe, in der Folge der Fälle im Enum; diese Folge gibt der Prüfer dem Lauf mit den Typen, unter dem Namen jedes Falls ([[TICK-01]]).

```python
@functools.lru_cache(maxsize=32)
def case_order(trees):
    """('case', name) -> where the case stands in its enum."""
    return {('case', c): k for cases in (LIBRARY_CASES, *(cases for tree, cases in defined(trees).enums.values())) for k, c in enumerate(cases)}


TYPED.append(case_order)


def seconds(dt):
    """The time of tick-dt in seconds, the nearest number in binary32."""
    return rounded(dt, SECOND, False)


AT_TICK_DT.append(lambda facts: [x for x in facts.notes.get('xfades', []) if TIME in xfade_parts(x)[1]])


def faded(held, case, units, t):
    """The weights after so much time in which the value was of this case: case -> (value, weight), this case last."""
    step = apply_operator('/', [seconds(units), t])                                # FADE-32
    stored = {c: (v, apply_operator('-', [w, step])) for c, (v, w) in held.items() if c != case}
    stored = {c: (v, w) for c, (v, w) in stored.items() if w > 0.0}                 # FADE-33
    value, weight = held.get(case, (None, None))
    stored[case] = (value, step if weight is None else apply_operator('+', [weight, step]))
    return {c: (v, min(1.0, w)) for c, (v, w) in stored.items()}                    # FADE-36


def timed(node, value, t, run):
    """The weights the operator behind :time gives to xfade in this tick: (value, weight) in the order of the enum."""
    before, case = run.cells.get((node.path, TIME)), value.name
    if before is None or t <= 0.0:
        stored = {case: (value, 1.0)}                                              # FADE-31, FADE-34
    else:
        time, last = lapse(node.path, run), list(before)[-1]
        own = time.whole if last == case else time.beat                            # in a gap the case before went on (LAG-15)
        stored = faded(faded(before, last, time.whole - own, t) if own < time.whole else before, case, own, t)
        stored[case] = (value, stored[case][1])                                     # FADE-35
    held = {c: v for c, (v, w) in (before or {}).items()}
    run.fresh[(node.path, TIME)] = {c: (into_cell(v, held.get(c), run), w) for c, (v, w) in stored.items()}     # STATE-43
    order = sorted((c for c, (v, w) in stored.items() if w > 0.0), key=lambda c: run.types[('case', c)])     # FADE-33
    total = stored[order[0]][1]
    for c in order[1:]:
        total = apply_operator('+', [total, stored[c][1]])
    return tuple((value if c == case else from_cell(stored[c][0]), apply_operator('/', [stored[c][1], total])) for c in order)
```
