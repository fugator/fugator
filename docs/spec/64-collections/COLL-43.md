---
type: rule
id: COLL-43
title: "iterate macht höchstens :max Schritte"
status: decided
decisions:
  - "[[ADR-0052]]"
---
# COLL-43 `iterate` macht höchstens `:max` Schritte

> Ist die Schrittzahl von `iterate` größer als `:max`, macht es `:max` Schritte, und die Runtime warnt.

N8 ([[ADR-0052]], P1). Das Beispiel aus dem Dokument bei n = 10:

```fuga clean value=256
(let [n 10]
  (iterate 1 n (fn [s i] (* s 2)) :max 8))
```

Ist die Schrittzahl nicht größer, gilt sie:

```fuga clean value=8
(let [n 3]
  (iterate 1 n (fn [s i] (* s 2)) :max 8))
```

Die Warnung der Runtime zeigt das Modell nicht (Kasten `warnings` in [[20-expressions]]). Ein `:max` unter null zählt wie null ([[COLL-63]]).

Eine Schrittzahl ist eine ganze Zahl; was ein `Float` dort ist, sagen die Typen, und das Modell hält an:

```fuga finding=E-TYP-09@1
(iterate 1 2.5 (fn [s i] s))
```

Den Typ von `p` im Delegate von `generate` kennt der Prüfer nicht (Kasten `raster-signatures` in [[67-rasters]]), und das Modell hält beim Rechnen an:

```fuga clean open=raster-signatures
(generate (vox 2 1 1) (fn [p] (iterate 1 p (fn [s i] (* s 2)) :max 8)))
```

## Modell

```python
def steps(node, n, env, run):
    """How many steps: below zero like zero, beyond :max only :max."""
    options = call_parts(node)[1]
    limit = bound(evaluate(options[':max'], env, run)) if ':max' in options else None
    return bound(n) if limit is None else min(bound(n), limit)
```
