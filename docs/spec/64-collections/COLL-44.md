---
type: rule
id: COLL-44
title: ":max an iterate ist auf der CPU freiwillig"
status: decided
decisions:
  - "[[ADR-0052]]"
implementation: "`steps` in [[COLL-43]]"
---
# COLL-44 `:max` an `iterate` ist auf der CPU freiwillig

> Auf der CPU ist `:max` an `iterate` freiwillig, auch wenn die Schrittzahl kein Literal ist.

N10 ([[ADR-0052]], Karte zu P1 Teil 4). Das Beispiel aus dem Dokument, mit `xs` = `[7 7 7]`:

```fuga clean value=8
(let [xs [7 7 7]]
  (iterate 1 (count xs) (fn [s i] (* s 2))))
```

Was auf der GPU gilt, gehört zum Paket Raster und GPU; das Modell rechnet nur auf der CPU.
