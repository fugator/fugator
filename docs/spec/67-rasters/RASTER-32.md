---
type: rule
id: RASTER-32
title: "Direkt passende Typen gehen vor"
status: decided
source: "E9 Regel 7"
decisions:
  - "[[ADR-0058]]"
implementation: ""Instanzen kennt das Modell nicht (Kasten interfaces in [[59-interfaces]]).""
---
# RASTER-32 Direkt passende Typen gehen vor

> Direkt passende Typen (Instanzen) gehen vor.

Der Satz aus E9 Regel 7, wörtlich ([[ADR-0058]], Z1.28). Hat ein Interface eine Instanz für `Float` und eine für `(Texture Float)`, nimmt der Aufruf mit einem Raster die zweite, ohne Lifting. Interfaces und Instanzen kennt das Modell nicht; es hält an `definterface` (Kasten `interfaces` in [[59-interfaces]]):

```fuga clean open=library
(definterface Hell [T] (hell [(x T)] -> Float))
(instance Hell Float (hell [(x Float)] -> Float x))
(hell 1.0)
```
