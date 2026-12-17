---
type: rule
id: EACH-10
title: "Kürzeste Länge ohne :wrap, die erste mit :wrap"
status: decided
decisions:
  - "[[ADR-0052]]"
---
# EACH-10 Kürzeste Länge ohne `:wrap`, die erste mit `:wrap`

> Ohne `:wrap` läuft ein `for-each` über mehrere Sammlungen bis zur kürzesten; mit `:wrap true` bestimmt die erste die Länge, die weiteren werden im Kreis gelesen, und ist eine leer, ist das Ergebnis leer.

Der zweite Satz von Z7 ([[ADR-0052]]). Er sagt mit den Worten des Pakets, was [[EACH-06]] und [[EACH-07]] aus E2 und kern 5.2 Nr. 2 sagen, und nennt ausdrücklich „mehrere Sammlungen“; welche nebeneinander stehen dürfen, sagt [[COLL-21]].

```fuga finding=W-HINWEIS-05@1 value=[2|4]
(for-each [x [1 2 3] y [1 2]] (+ x y))
```

```fuga clean value=[1|2|1|2|1]
(for-each [i (range 5) c [1 2] :wrap true] c)
```

```fuga clean value=[]
(for-each [i (range 3) c (list Int) :wrap true] c)
```

Ohne `:wrap` hat der `for-each` so viele Elemente wie die kürzeste Sammlung, und `check` gibt den Hinweis `W-HINWEIS-05`, weil beide Längen beim Übersetzen bekannt und verschieden sind ([[COLL-54]]; das Beispiel und die zwei folgenden kamen von [[EACH-06]]):

```fuga finding=W-HINWEIS-05@1 value=[11|22]
(for-each [x [1 2 3] y [10 20]] (+ x y))
```

Von [[EACH-06]], das mit [[ADR-0080]] wegfiel:

```fuga finding=W-HINWEIS-05@1 value=[0|8]
(for-each [i (range 2) x [7 8 9]] (* i x))
```

Sind die Längen gleich, gibt es keinen Hinweis:

```fuga clean value=[0|6|14]
(for-each [x [5 6 7] i (range 3)] (* x i))
```

Mit `:wrap true` bleibt es bei der Länge der ersten, auch wenn sie kürzer ist (von [[EACH-07]]):

```fuga clean value=[4|6]
(for-each [x [1 2] y [3 4 5] :wrap true] (+ x y))
```

## Modell

Jedes Element bekommt eine Zeile: aus jeder Sammlung Position und Wert. Ohne `:wrap` endet die Zeilenfolge mit der kürzesten Sammlung; mit `:wrap` liest `wrapped` die weiteren im Kreis (beides kam mit [[ADR-0080]] von [[EACH-06]] und [[EACH-07]]).

```python
def rows_of(node, collections, options):
    """For each element the (position, value) it takes from each collection: up to the shortest."""
    lists = [members(c, node) for c in collections]
    if ':wrap' in options and len(lists) > 1:
        return wrapped(lists)
    return [list(row) for row in zip(*lists)]
```

```python
def wrapped(lists):
    """With :wrap true the first gives the length and the others are read in a circle; one empty, all empty."""
    if not all(lists):
        return []
    return [[l[i % len(l)] for l in lists] for i in range(len(lists[0]))]
```
