---
type: rule
id: COLL-63
title: "Eine Grenze unter null zählt wie null"
status: decided
decisions:
  - "[[ADR-0071]]"
---
# COLL-63 Eine Grenze unter null zählt wie null

> Eine Grenze unter null zählt wie null: das n von `bounded`, `:max` und `:capacity`.

Der Satz N8 aus [[ADR-0071]]; er beantwortet [[NR-61]] ohne Karte. Für die Schrittzahl gilt es schon ([[COLL-11]]): „Eine Schrittzahl unter null zählt wie null.“ „Wie null“ heißt: Es gilt, was der Satz der Grenze für null sagt, mit seiner Warnung der Runtime, wo er eine nennt ([[COLL-12]], [[COLL-43]]), und ohne eine eigene für die Zahl unter null. Die Warnungen der Runtime zeigt das Modell nicht (Kasten `warnings` in [[20-expressions]]).

```fuga clean value=[]
(bounded [1 2 3] -1)
```

`:max` meint jedes `:max` einer Sammlung, an `iterate`, `iterate-all` und `iterate-until`:

```fuga clean value=1
(iterate 1 2 (fn [s i] (* s 2)) :max -1)
```

```fuga clean value=[1]
(iterate-all 1 2 (fn [s i] (* s 2)) :max -1)
```

```fuga clean value=0
(iterate-until 0 (fn [x i] (+ x 1)) (fn [x] (< 3 x)) :max -1)
```

`:capacity` gilt für einen Pool auf der CPU:

```fuga clean value=0
(count (pool Int :capacity -1 :domain :cpu))
```

und ebenso für einen auf der GPU, wo ein Pool ohne `:domain` liegt; `count` gibt dort ein Raster mit null Dimensionen ([[GPU-04]]):

```fuga clean value=gpu[0]
(count (pool Int :capacity -1))
```

Eine Grenze über null bleibt, wie sie ist:

```fuga clean value=[1|2]
(bounded [1 2 3] 2)
```

Den Typ von `p` im Delegate von `generate` kennt der Prüfer nicht (Kasten `raster-signatures` in [[67-rasters]]), und das Modell hält beim Rechnen an:

```fuga clean open=raster-signatures
(generate (vox 2 1 1) (fn [p] (iterate 1 3 (fn [x i] x) :max p)))
```

## Modell

```python
def bound(n):
    """A bound below zero counts like zero: the n of bounded, :max and :capacity (COLL-63)."""
    one_kind('eine Grenze', (n,), ('Int',))
    return max(n, 0)
```
