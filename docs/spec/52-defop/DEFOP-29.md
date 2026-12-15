---
type: rule
id: DEFOP-29
title: "`|>` setzt in den ersten positionellen Parameter ein"
status: decided
source: "K1 Regel 5"
decisions:
  - "[[ADR-0063]]"
implementation: "`piped` in [[DEFOP-31]]"
---
# DEFOP-29 `|>` setzt in den ersten positionellen Parameter ein

> `|>` setzt in den ersten positionellen Parameter ein.

Z1.21 ([[ADR-0063]]). Der Wert links kommt an die Stelle des ersten positionellen Arguments; die benannten Argumente bleiben, wo sie stehen. Der Wert ist 1.5:

```fuga clean value=1.5
(defop wackeln [(x Float) :wobble (wobble Float :default 0.0)] -> Float (+ x wobble))
(|> 1.0 (wackeln :wobble 0.5))
```

Ohne benanntes Argument ist der Wert 1.0, weil `wobble` seine Vorgabe nimmt ([[DEFOP-33]]):

```fuga clean value=1.0
(defop wackeln [(x Float) :wobble (wobble Float :default 0.0)] -> Float (+ x wobble))
(|> 1.0 (wackeln))
```

Wie `|>` den Aufruf ausschreibt, sagt [[DEFOP-31]].
