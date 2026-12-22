---
type: rule
id: MATH-40
title: "`fade`"
status: decided
decisions:
  - "[[ADR-0107]]"
---
# MATH-40 `fade`

> `(fade c k)` ist `(* (clamp k 0.0 1.0) c)`.

Satz N35 zu P13 und P18 ([[ADR-0107]]). Mit [[LIB-43]] wird die Farbe über alle vier Kanäle durchsichtiger, wie die Karte 6 von [[ADR-0088]] es will. SZ-16 blendet so mit `dissolve` aus, 15-strich-leben mit `s.alpha`; `clamp` hält `k` zwischen 0 und 1, damit ein Regler über seinen Bereich hinaus keine Farbe über 1 macht.

```fuga clean value=[0.5|0.0|0.0|0.5]
(let [c (fade (rgb 1 0 0) 0.5)] [c.r c.g c.b c.a])
```

```fuga clean value=[0.75|0.75|0.75|0.75]
(let [c (|> (rgb 1 1 1) (fade (- 1 0.25)))] [c.r c.g c.b c.a])
```

```fuga clean value=[1.0|0.0|0.0|1.0]
(let [c (fade (rgb 1 0 0) 1.5)] [c.r c.g c.b c.a])
```

```fuga clean value=[0.0|0.0|0.0|0.0]
(let [c (fade (rgb 1 0 0) -1.0)] [c.r c.g c.b c.a])
```

```fuga finding=E-TYP-09@1
(fade 0.5 (rgb 1 0 0))
```

## Modell

```python
TYPERS['fade'] = lambda node, t: typed_call('fade', node, t, (COLOR, FLOAT), COLOR)


@form('fade')
def eval_fade(node, env, run):
    c, k = library_values('fade', node, env, run)
    return paired('*', f_clamp(k, 0.0, 1.0), c)
```
