---
type: rule
id: REC-04
title: "Ein Feldpfad auf ein fehlendes Feld"
status: proposed
decisions:
  - "[[ADR-0036]]"
implementation: "noch keine: Das Modell kennt keine Records und keine Feldpfade (Kästen `records` in [[56-records]] und `values` in [[20-expressions]])"
---
# REC-04 Ein Feldpfad auf ein fehlendes Feld

> Ein Feldpfad wie `p.pos` auf ein Feld, das der Typ nicht hat, ist ein Fehler.

Bestätigt als Z6 ([[ADR-0036]]). kern 4.1 Nr. 4 unterscheidet „bloßer Name oder Feldpfad“; `p.pos` ist ein Feldpfad auf das Feld `pos` des Werts von `p`. `Dot` hat kein Feld `y`, und das ist ein Fehler:

```fuga clean open=library
(defrecord Dot (id Int) (x Float))
(let [p (Dot :id 1 :x 0.5)]
  p.y)
```

Mit `p.x` ist der Wert 0.5:

```fuga clean open=library
(defrecord Dot (id Int) (x Float))
(let [p (Dot :id 1 :x 0.5)]
  p.x)
```

Ein `Int` hat gar keine Felder:

```fuga clean open=values
(let [p 1]
  p.farbe)
```
