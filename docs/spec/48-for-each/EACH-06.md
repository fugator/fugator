---
type: rule
id: EACH-06
title: "Mehrere Listen laufen bis zur kürzesten Länge"
status: dropped
source: "befunde E2"
decisions:
  - "[[ADR-0052]]"
---
# EACH-06 Mehrere Listen laufen bis zur kürzesten Länge

> `for-each` ist die einzige Form "pro Element" (`:index`, mehrere Listen mit kürzester Länge).

Die Regel ist mit [[ADR-0080]] (Karte 4) weggefallen: [[EACH-01]] sagt, dass `for-each` die einzige Form pro Element ist; `:index` sagen [[EACH-04]] und [[EACH-09]], mehrere Listen bis zur kürzesten [[EACH-10]]. Ihre Beispiele, die dort noch fehlten, und ihr Code stehen jetzt dort; was hier folgt, steht als Zeugnis, und das Modell lädt es nicht mehr.

Der Satz aus E2 in `korpus/befunde.md`, wörtlich. kern 5.2 Nr. 2 sagt dafür „Mehrere Sammlungen laufen bis zur kürzesten Länge.“; wo kern anders lautet als die Befunde, gilt nach seiner Vorrede deren Wortlaut, und Z15 macht ihn zur Regel ([[ADR-0052]]). „Listen“ heißt hier Listen und `Seq`: Ein Pool und Events stehen allein ([[COLL-21]], Karte zu P4).

Ohne `:wrap` hat der `for-each` so viele Elemente wie die kürzeste Sammlung, und `check` gibt den Hinweis `W-HINWEIS-05`, weil beide Längen beim Übersetzen bekannt und verschieden sind ([[COLL-54]]):

```fuga finding=W-HINWEIS-05@1 value=[11|22]
(for-each [x [1 2 3] y [10 20]] (+ x y))
```

```fuga finding=W-HINWEIS-05@1 value=[0|8]
(for-each [i (range 2) x [7 8 9]] (* i x))
```

Sind die Längen gleich, gibt es keinen Hinweis:

```fuga clean value=[0|6|14]
(for-each [x [5 6 7] i (range 3)] (* x i))
```

## Modell

Jedes Element bekommt eine Zeile: aus jeder Sammlung Position und Wert. Ohne `:wrap` endet die Zeilenfolge mit der kürzesten Sammlung; mit `:wrap` gilt [[EACH-07]].

```python
def rows_of(node, collections, options):
    """For each element the (position, value) it takes from each collection: up to the shortest."""
    lists = [members(c, node) for c in collections]
    if ':wrap' in options and len(lists) > 1:
        return wrapped(lists)
    return [list(row) for row in zip(*lists)]
```
