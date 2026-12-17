---
type: rule
id: COLL-11
title: "Eine Schrittzahl unter null zählt wie null"
status: decided
decisions:
  - "[[ADR-0052]]"
implementation: "`eval_range` in [[COLL-10]] und `steps` in [[COLL-43]]"
---
# COLL-11 Eine Schrittzahl unter null zählt wie null

> Eine Schrittzahl unter null zählt wie null.

N9 ([[ADR-0052]], Karte zu P1 Teil 3). Das gilt für `iterate` und `iterate-all` und, wie die Karte sagt, für `(range n)`. Bei n = −2 ergibt das Beispiel aus dem Dokument den Startwert:

```fuga clean value=1
(let [n -2]
  (iterate 1 n (fn [s i] (* s 2)) :max 8))
```

```fuga clean value=[5]
(iterate-all 5 -1 (fn [s i] (+ s 1)))
```

```fuga clean value=[]
(range -1)
```

```fuga clean value=[]
(let [n 0]
  (for-each [i (range (- n 1))] i))
```

Auch für den Prüfer hat `(range -1)` die Länge 0; neben einer Liste mit einem Element gibt es darum den Hinweis aus [[COLL-54]]:

```fuga finding=W-HINWEIS-05@1 value=[]
(for-each [x [5] i (range -1)] x)
```

Für eine Grenze unter null, an `bounded`, an `:max` und an `:capacity`, sagt der Satz nichts; dort gilt [[COLL-63]].
