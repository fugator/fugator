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

Welche Art `xs` hat, zeigt hier erst der Aufruf; dann steht fest, dass `f` eine Liste gibt:

```fuga finding=E-TYP-06@2
(let [f (fn [xs] (for-each [x xs] 1))]
  (not (f [1])))
```

Über einen Pool ist es ein Pool mit derselben Belegung (kern 5.2 Nr. 4, [[COLL-17]]). Hier hat der Pool drei belegte Plätze mit 0, 10 und 20, und das Ergebnis trägt an denselben Plätzen `Bool`:

```fuga clean value=<true|true|false>
(for-each [p (pool Int :capacity 3 :domain :cpu :init (fn [i] (* i 10)))]
  (< p 15))
```

Über Events sind es wieder Events, an den Positionen der Elemente. Events kommen aus Ports ([[61-ports]]). Hier liefert das Gerät `stift` in Tick 1 von `main` zwei ([[86-devices]]):

```fuga clean value=[],[10|12]
(OscIn stift :port 9000 :out [(punkte (Events Int))])
(for-each [x (port stift punkte)] (* x 2))
;; @ 1 stift punkte 5
;; @ 1 stift punkte 6
```

Hat der Körper den Typ `Unit`, hat der `for-each` den Typ `Unit` ([[EFFECT-05]]); darum grenzt der Satz ihn aus.

Das Ergebnis ist eine Sammlung, auch wo der Typ des Körpers erst später feststeht, weil er eine Funktion aufruft oder einen Parameter liest, deren Typ erst ein Aufruf festlegt. Als Bedingung eines `if`, die ein `Bool` ist ([[IF-04]]), ist das `E-TYP-06` ([[COLL-03]]):

```fuga finding=E-TYP-06@2
(let [g (fn [q] 1)]
  (if (for-each [q [1 2]] (g q)) 1 2))
```

Ebenso, wo `range` ein `Int` erwartet. Der Befund steht in der Zeile des `for-each`, denn der passt nicht ([[TYPE-26]]), wie dort, wo der Prüfer den Typ des Körpers gleich kennt:

```fuga finding=E-TYP-06@2
(let [f (fn [k] (range
                  (for-each [q [1 2]] k)))]
  (f 1))
```

Welche Werte ein Pool trägt, sagt [[COLL-15]]: Werte fester Größe. Liefert der Körper über einem Pool eine Liste, ist das `E-TYP-09`:

```fuga finding=E-TYP-09@1
(for-each [p (append (pool Int :capacity 2 :domain :cpu) [1])] [p p])
```

Auch in einem `fn`, dessen Sammlung erst der Aufruf bringt, gibt ein Körper vom Typ `Unit` kein Ergebnis ([[EFFECT-05]]):

```fuga clean value=()
(let [f (fn [xs] (for-each [x xs] (nothing)))]
  (f [1]))
```

Die Elemente des Ergebnisses sind, was der Körper gibt, auch eine Zahl, deren Typ erst ihr Gebrauch festlegt ([[NUM-08]]):

```fuga clean value=[3.5|3.5]
(for-each [y (for-each [x [1 2]] 3)] (+ y 0.5))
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
    places = list(first.places)
    for row, value in zip(rows, results):
        places[row[0][0]] = value
    return Pool(tuple(places), first.fills, first.filled, first.ring, first.gpu)
```
