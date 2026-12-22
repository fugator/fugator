---
type: rule
id: EACH-03
title: "Das Ergebnis hat die Art der ersten Sammlung"
status: decided
decisions:
  - "[[ADR-0052]]"
---
# EACH-03 Das Ergebnis hat die Art der ersten Sammlung

> Hat der Körper eines `for-each` nicht den Typ `Unit`, hat sein Ergebnis die Art seiner ersten Sammlung: über eine Liste eine Liste, über Events Events, jedes an der Position seines Elements in der Tick-Ordnung.

Satz N1 zu F1, Antwort A ([[ADR-0052]]): „Art der ersten Sammlung“. Über eine Liste ist das Ergebnis eine Liste, auch wenn daneben eine `Seq` läuft:

```fuga clean value=[0|6|14]
(for-each [x [5 6 7] i (range 3)] (* x i))
```

Über einen Pool ist es ein Pool mit derselben Belegung (kern 5.2 Nr. 4, [[COLL-17]]). Hier hat der Pool drei belegte Plätze mit 0, 10 und 20, und das Ergebnis trägt an denselben Plätzen `Bool`:

```fuga clean value=<true|true|false>
(for-each [p (pool Int :capacity 3 :domain :cpu :init (fn [i] (* i 10)))]
  (< p 15))
```

Über Events sind es wieder Events, an den Positionen der Elemente. Events kommen aus Ports ([[61-ports]]). Hier liest das Programm den Port des Geräts `stift`, keiner Island des Programms, und dort hält das Modell an (Kasten `sources` in [[61-ports]]):

```fuga clean open=sources
(let [pen (port stift pen)]
  (for-each [e pen] 1))
```

Hat der Körper den Typ `Unit`, hat der `for-each` den Typ `Unit` ([[EFFECT-05]]); darum grenzt der Satz ihn aus.

Das Ergebnis ist eine Sammlung, auch wo der Körper eine Funktion aufruft, deren Typ erst ihr Aufruf festlegt. Wo ein Element erwartet wird, ist es `E-TYP-06` ([[COLL-03]]); hier erwartet das `if` einen `Bool` wie sein anderer Zweig ([[TYPE-04]]):

```fuga finding=E-TYP-06@2
(let [g (fn [q] 1)]
  (if false true (for-each [q [1 2]] (g q))))
```

Ebenso, wo `range` ein `Int` erwartet:

```fuga finding=E-TYP-06@1
(let [f (fn [k] (range (for-each [q [1 2]] k)))] (f 1))
```

Liefert die Funktion nichts, ist das Ergebnis `Unit`, und wo ein `Bool` erwartet wird, ist das `E-TYP-09` ([[TYPE-04]]):

```fuga finding=E-TYP-09@2
(let [g (fn [q] (nothing))]
  (if false true (for-each [q [1 2]] (g q))))
```

Welche Werte ein Pool trägt, sagt [[COLL-15]]: Werte fester Größe. Liefert der Körper über einem Pool eine Liste, ist das `E-TYP-09`:

```fuga finding=E-TYP-09@1
(for-each [p (append (pool Int :capacity 2 :domain :cpu) [1])] [p p])
```

## Modell

Über einen Pool trägt das Ergebnis die Werte des Körpers an den Plätzen der Elemente und behält Generationen und die Ordnung des Belegens.

Hat der Körper den Typ `Unit`, ist der Wert des `for-each` `Unit` ([[EFFECT-05]]). Den Typ des Körpers legt der Prüfer am Text fest ([[54-types]]), auch wo der Körper nie läuft, wie über einer leeren Sammlung.

Hier hat der Körper den Typ `Bool`, den einer Liste und `Int`, den Typ der Elemente:

```fuga clean value=[]
(for-each [x (list Int)] true)
```

```fuga clean value=[]
(for-each [x (list Int)] [x])
```

```fuga clean value=[]
(for-each [x (list Int)] x)
```

Ebenso beim Index, der ein `Int` ist, und bei einem Namen, den das Programm bindet, auch wenn er wie ein Operator heißt ([[LET-10]]): Hier ist `+` eine Funktion, die nichts liefert, dort das Element, ein `Int`, das niemand aufrufen kann:

```fuga clean value=[]
(for-each [x (list Int) :index i] i)
```

```fuga clean value=()
(let [+ (fn [a b] (nothing))]
  (for-each [x (list Int)] (+ 1 2)))
```

```fuga finding=E-TYP-09@1
(for-each [+ (list Int)] (+ 1 2))
```

```python
def result_of(node, first, rows, results, run):
    """The result has the kind of the first collection: over events events, over a pool the same places are filled. Has the body the type Unit, the for-each has it too (EFFECT-05)."""
    if run.types[written(node.path)] == 'Unit':
        return UNIT
    if isinstance(first, Events):
        return events_at(events_of(None), results, [first.at[row[0][0]] for row in rows])
    if not isinstance(first, Pool):
        return Items(results)
    if '?' in run.types[written(node.path)]:
        not_modelled('raster-signatures', f'das Ergebnis des for-each in Zeile {node.line} über einen Pool: der Typ seiner Elemente')
    places = list(first.places)
    for row, value in zip(rows, results):
        places[row[0][0]] = value
    return Pool(tuple(places), first.fills, first.filled, first.ring, first.gpu)
```
