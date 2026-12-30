---
type: rule
id: EACH-02
title: "Das Ergebnis ist der Wert des Körpers pro Element"
status: decided
decisions:
  - "[[ADR-0052]]"
  - "[[ADR-0080]]"
---
# EACH-02 Das Ergebnis ist der Wert des Körpers pro Element

> Das Ergebnis eines `for-each` ist der Wert seines Körpers pro Element.

Der Wortlaut steht so in [[ADR-0080]] (Karte 6) und sagt als ganzer Satz, was hier vorher stand: „Das Ergebnis ist der Wert des Körpers pro Element.“, mit der Quelle kern 5.2 Nr. 1 (E2). Wo die Erläuterung von Quelle oder Wortlaut spricht, meint sie diesen alten Wortlaut.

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

Ein Körper nimmt mehrere Ausdrücke; vor dem letzten steht nur, was den Typ `Unit` hat ([[LET-12]]). Hier ist die `1` ein `Int` und nach [[LET-12]] ein Fehler:

```fuga finding=E-TYP-08@1
(for-each [x [1 2]] 1 (* x 2))
```

Ebenso ist hier das erste `x` ein `Int`; das sieht der Prüfer an den Elementen von `[1 2]` ([[64-collections]]):

```fuga finding=E-TYP-08@1
(for-each [x [1 2]] x (* x 2))
```

Ebenso, wenn dort ein Name steht: Der Prüfer kennt den Typ der Elemente auch dann ([[TYPE-01]]):

```fuga finding=E-TYP-08@2
(let [xs [1 2]]
  (for-each [x xs] x (* x 2)))
```

`(nothing)` hat den Typ `Unit`, und der Wert pro Element ist der des letzten Ausdrucks:

```fuga clean value=[2|4]
(for-each [x [1 2]] (nothing) (* x 2))
```

Welche Art das Ergebnis hat, sagt [[EACH-03]]; hat der Körper den Typ `Unit`, gilt [[EFFECT-05]].

Ein Wert auf der GPU ist im Körper über einem Pool auf der GPU sein Texel ([[GPU-79]]):

```fuga clean value=gpu<0.5|_>
(let [m (mean (fill (pixels 2 1) 0.5) :else 0.0)]
  (for-each [x (append (pool Float :capacity 2) [0.5])] m))
```

## Modell

Der `for-each` rechnet seine Sammlungen und daraus die Zeilen: je Element, was es aus jeder Sammlung nimmt ([[EACH-10]]). Er schreibt das Bit der obersten Ebene, denn der Ausdruck hinter `:key` fragt danach vielleicht erst in einem späteren Tick, wenn das erste Element kommt ([[ENTER-03]]). Dann bekommt jedes Element seinen Schlüssel ([[EACH-26]]) und seinen Ort ([[EACH-12]], [[EACH-28]]). Für jedes Element bindet er die Namen ([[EACH-13]]), schreibt das Bit des Elements ([[EACH-14]]) und rechnet den Körper unter dem Ort des Elements, Ausdruck für Ausdruck ([[LET-05]]): an dem Ort des Elements, dann `AT`, dann dem Ort, an dem der Körper geschrieben steht, wie bei jeder Instanz ([[20-expressions]]), auch in einem `for-each`, der selbst in einem Element liegt. Was in diesem Lauf fehlt, endet ([[EACH-16]]).

```python
def in_element(place, run):
    """This place, and before it as much of the element that computes as it does not name itself: the body of a fn stands
    elsewhere, and what stands in an element of a for-each in it begins with that one."""
    n = 0
    while not lies_in(place, run.element[n:]):
        n += 1
    return run.element[:n] + place


@form('for-each')
def eval_for_each(node, env, run):
    pairs, options, body = each_parts(node)
    collections = all_of([tried(evaluate, c, env, run) for name, c in pairs])
    rows = rows_of(node, collections, options)
    top_level_runs(run)                                  # like a fn: a :key may read the bit of the top level in a later tick
    keys = [key_of(node, row, collections[0], options, env, run) for row in rows]
    places = [element(node, key, rank) for key, rank in zip(keys, ranked(keys))]
    results = []
    there = replace(run, on_gpu=True) if isinstance(collections[0], Pool) and collections[0].gpu else run     # GPU-05
    for row, place in zip(rows, places):
        inner = bound(node, row, env, place, run)
        entering(place, run)
        results.append(tried(evaluate_body, [placed(e, place + (AT,) + written(e.path)) for e in body], inner, replace(there, element=in_element(place, run))))
    ended(node, places, run)
    return result_of(node, collections[0], rows, all_of(results), run)    # one missing, all missing (EACH-37)
```
