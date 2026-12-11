---
type: rule
id: EACH-02
title: "Das Ergebnis ist der Wert des Körpers pro Element"
status: decided
source: "kern 5.2 Nr. 1 (E2)"
decisions:
  - "[[ADR-0052]]"
---
# EACH-02 Das Ergebnis ist der Wert des Körpers pro Element

> Das Ergebnis ist der Wert des Körpers pro Element.

Der zweite Satz von kern 5.2 Nr. 1, wörtlich ([[ADR-0052]], Z15). Der Körper läuft für jedes Element einmal, mit dem Element unter dem Namen davor, und sein Wert steht im Ergebnis an der Stelle des Elements:

```fuga clean value=[true|false|false]
(for-each [x [1 2 3]] (< x 2))
```

```fuga clean value=[2|5|10]
(for-each [x [1 2 3]]
  (let [y (* x x)]
    (+ y 1)))
```

Über eine leere Sammlung läuft der Körper nie, und das Ergebnis ist leer:

```fuga clean value=[]
(for-each [x (list Int)] (* x 2))
```

Ein Körper nimmt mehrere Ausdrücke; vor dem letzten steht nur, was den Typ `Unit` hat ([[LET-12]]). Hier ist das erste `x` ein `Int` und nach [[LET-12]] ein Fehler. Das Modell kennt keinen Typ `Unit` und hält an einem Körper mit mehr als einem Ausdruck an (Kasten `effects` in [[30-names]]):

```fuga clean open=effects
(for-each [x [1 2]] x (* x 2))
```

Welche Art das Ergebnis hat, sagt [[EACH-03]]; hat der Körper den Typ `Unit`, gilt [[EFFECT-05]].

## Modell

Der `for-each` rechnet seine Sammlungen und daraus die Zeilen: je Element, was es aus jeder Sammlung nimmt ([[EACH-06]]). Dann bekommt jedes Element seinen Schlüssel ([[EACH-25]]) und seinen Ort ([[EACH-12]], [[EACH-28]]). Für jedes Element bindet er die Namen ([[EACH-13]]), schreibt das Bit des Elements ([[EACH-14]]) und rechnet den Körper unter dem Ort des Elements. Was in diesem Lauf fehlt, endet ([[EACH-16]]).

```python
@form('for-each')
def eval_for_each(node, env, run):
    pairs, options, body = each_parts(node)
    if len(body) > 1:
        not_modelled('effects', f'for-each in Zeile {node.line} mit {len(body)} Ausdrücken im Körper')
    collections = [evaluate(c, env, run) for name, c in pairs]
    rows = rows_of(node, collections, options)
    keys = [key_of(node, row, collections[0], options, env, run) for row in rows]
    places = [element(node, key, rank) for key, rank in zip(keys, ranked(keys))]
    results = []
    for row, place in zip(rows, places):
        inner = bound(node, row, env, place, run)
        entering(place, run)
        results.append(evaluate(placed(body[0], place + (AT,) + body[0].path), inner, run))
    ended(node, places, run)
    return result_of(node, collections[0], rows, results)
```
