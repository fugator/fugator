---
type: rule
id: GPU-33
title: "Feld vom Typ Id im Element eines GPU-Pools"
status: decided
source: "kern 9.2"
decisions:
  - "[[ADR-0058]]"
implementation: "Records und Id kennt das Modell nicht (Kasten records in [[56-records]])."
---
# GPU-33 Feld vom Typ Id im Element eines GPU-Pools

> Feld vom Typ `Id` im Element eines GPU-Pools

Zeile 8 von kern 9.2 ([[ADR-0058]]), mit dem Code `E-GPU-08`; der Ausweg ist `:domain :cpu` (F57). `(pool Teilchen :capacity 1000)` mit `(defrecord Teilchen (id Id) (pos Vec2))`; das Modell hält an `defrecord`:

```fuga clean open=library
(defrecord Teilchen (id Id) (pos Vec2))
(pool Teilchen :capacity 1000)
```
