---
type: rule
id: MATH-09
title: "`sin`, `cos` und `tan`"
status: decided
decisions:
  - "[[ADR-0107]]"
implementation: "Der Prüfer prüft die Typen; im Lauf hält das Modell am Wert an [[NR-77]] an (`bits_open` in [[78-math]]), wie [[CAM-06]] an `tan`."
---
# MATH-09 `sin`, `cos` und `tan`

> `(sin x)`, `(cos x)` und `(tan x)` sind Sinus, Kosinus und Tangens der `Float` `x` im Bogenmaß, als `Float`.

Satz N8 zu Karte 1 und W1 ([[ADR-0107]]), mit der Antwort A der Karte 1: „A: Bogenmaß, Kreis in Umdrehungen“. Welches Bit herauskommt, fragt [[NR-77]]; dort hält das Modell an. Unter dessen Antwort 1 wäre `(sin 0.42)` 0.40776044, der Winkel von 24°, um den SZ-12 die Schildkröte dreht.

```fuga clean open=NR-77
(sin 0.42)
```

```fuga clean open=NR-77
(let [w 0.42] (vec2 (sin w) (- 0.0 (cos w))))
```

```fuga clean open=NR-77
(tan (* pi (/ 1200.0 48000.0)))
```

Ein Zahlliteral ohne Punkt ist dort eine `Float` ([[NUM-08]]), auch wenn ein `let` es an einen Namen bindet ([[TYPE-02]]); ein `Int`, der es durch seinen Ausdruck ist, ist `E-TYP-09` ([[NUM-05]]):

```fuga clean open=NR-77
(sin 1)
```

```fuga clean open=NR-77
(let [n 1] (cos n))
```

```fuga finding=E-TYP-09@1
(let [n (floor-int 2.5)] (sin n))
```

```fuga finding=E-TYP-09@1
(sin true)
```

Über Vektoren rechnen sie nicht (P3), und eine Sammlung, wo ein Element erwartet wird, ist `E-TYP-06` ([[COLL-03]]):

```fuga finding=E-TYP-09@1
(sin (vec2 0.0 1.0))
```

```fuga finding=E-TYP-06@1
(sin (list 0.0 1.0))
```

```fuga finding=E-AUFRUF-01@1
(cos 0.0 1.0)
```

Ein `fn`, den niemand ruft, rechnet nichts; der Prüfer gibt seinem Parameter den Typ `Float`:

```fuga clean value=1
(let [f (fn [x] (tan x))]
  1)
```

## Modell

```python
TYPERS['sin'] = TYPERS['cos'] = TYPERS['tan'] = lambda node, t: floats(node.items[0].text, node, t, 1)


@form('sin')
@form('cos')
@form('tan')
def eval_angle_function(node, env, run):
    head = node.items[0].text
    bits_open(head, node, *library_values(head, node, env, run))
```
