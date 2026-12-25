---
type: rule
id: LINE-14
title: "Zwei Keys zur selben Zeit"
status: decided
decisions:
  - "[[ADR-0145]]"
implementation: "`track_value` in [[LINE-11]]"
---
# LINE-14 Zwei Keys zur selben Zeit

> Haben zwei `Key` dieselbe Zeit, gilt dort der spätere im Text.

T9 des Pakets ([[ADR-0145]], P11). So schreibt man einen Sprung: Bis vor 0:04 geht der Wert auf den ersten zu, ab 0:04 vom zweiten weg.

```fuga clean value=[0.75|5.0|6.0]
(Timeline stueck (Track wind (Key 0:00 0.0) (Key 0:04 1.0) (Key 0:04 5.0) (Key 0:06 7.0)))
(let [w (fn [s] (track stueck.wind (seconds s)))] [(w 3.0) (w 4.0) (w 5.0)])
```

Auch am ersten:

```fuga clean value=[1.0|2.0]
(Timeline stueck (Track wind (Key 0:04 1.0) (Key 0:04 2.0)))
(let [w (fn [s] (track stueck.wind (seconds s)))] [(w 3.0) (w 4.0)])
```
