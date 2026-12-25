---
type: rule
id: LINE-33
title: "Der Anteil auf dem Weg"
status: decided
decisions:
  - "[[ADR-0145]]"
implementation: "`share` in [[95-timeline]], `between` in [[LINE-12]] und `curved` in [[LINE-13]]"
---
# LINE-33 Der Anteil auf dem Weg

> Der Anteil u zwischen zwei `Key` ist (k − a)/(b − a) mit ihren Zeiten a und b, aus dem genauen Bruch einmal gerundet zur nächsten `Float`, bei Gleichstand zu der mit gerader letzter Stelle; der Wert dort ist `(lerp x y u)`, mit einer Kurve `(lerp x y (ease-in u))`, ebenso mit `ease-out` und `ease-in-out`.

Aus dem Bau des Pakets ([[ADR-0145]], Nachtrag 2): Er sagt [[LINE-12]] und [[LINE-13]] auf das Bit genau, wie [[ANIM-09]] es für eine Animation tut. Ein Drittel des Wegs von 0.1 bis 0.7, gerade und mit Kurve:

```fuga clean value=[true|true]
(Timeline stueck
  (Track a (Key 0:00 0.1) (Key 0:03 0.7))
  (Track b (Key 0:00 0.1) (Key 0:03 0.7 :ease :out)))
(let [k (seconds 1.0) u (/ 1.0 3.0)]
  [(= (track stueck.a k) (lerp 0.1 0.7 u)) (= (track stueck.b k) (lerp 0.1 0.7 (ease-out u)))])
```

```fuga clean value=0.3333333432674408
(Timeline stueck (Track c (Key 0:00 0.0) (Key 0:03 1.0)))
(track stueck.c (seconds 1.0))
```
