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

Über einen Pool ist es ein Pool mit derselben Belegung (kern 5.2 Nr. 4, [[COLL-16]]). Hier hat der Pool drei belegte Plätze mit 0, 10 und 20, und das Ergebnis trägt an denselben Plätzen `Bool`:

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

Welche Werte ein Pool trägt, sagt [[COLL-15]]. Liefert der Körper über einem Pool eine Liste, hält das Modell an; Typen prüft es nicht (Kasten `signatures` in [[20-expressions]]):

```fuga clean open=signatures
(for-each [p (append (pool Int :capacity 2 :domain :cpu) [1])] [p p])
```

## Modell

Über eine `Seq` ist das Ergebnis wieder eine ([[COLL-09]]). Über einen Pool trägt das Ergebnis die Werte des Körpers an den Plätzen der Elemente und behält Generationen und die Ordnung des Belegens. Das Modell kennt Pools aus `Int`, `Float` und `Bool` ([[COLL-15]]); liefert der Körper anderes, hält es an.

```python
def result_of(node, first, rows, results):
    """The result has the kind of the first collection; over a pool the same places are filled."""
    values = items(results, f'das Ergebnis des for-each in Zeile {node.line}')
    if not isinstance(first, Pool):
        return as_seq(values, first.seq)
    if values.kind not in (int, float, bool, None):
        not_modelled('signatures', f'das Ergebnis des for-each in Zeile {node.line} über einen Pool')
    places = list(first.places)
    for row, value in zip(rows, results):
        places[row[0][0]] = value
    return pool_of(values.kind)(tuple(places), first.fills, first.filled, first.ring)
```
