---
type: rule
id: LINE-35
title: "Genau, wie sie dasteht"
status: decided
decisions:
  - "[[ADR-0145]]"
implementation: "`time_on` in [[LINE-03]]"
---
# LINE-35 Genau, wie sie dasteht

> Eine Zeit in einer `Timeline` gilt genau, wie sie dasteht; sie wird vorher keine `Float`.

Aus dem Bau des Pakets ([[ADR-0145]], Nachtrag 2). `0.1` sind genau sechs Ticks, und der Kopf ist in Tick 6 dort. `(seconds 0.1)` rechnet aus der `Float`, die 0.1 am nächsten ist ([[TIME-11]]), und liegt darum eine Spur dahinter:

```fuga clean value=[0|0],[0|0],[0|0],[0|0],[0|0],[0|0],[1|1],[1|1]
(Timeline stueck (Track a (Key 0 0) (Key 0.1 1)) (Track b (Key 0:00 0) (Key 0:00.1 1)))
(let [k (playhead stueck)] [(track stueck.a k) (track stueck.b k)])
```

```fuga clean value=true
(> (seconds 0.1) (+ tick-dt tick-dt tick-dt tick-dt tick-dt tick-dt))
```

Feiner als die Einheit der Show-Zeit geht es nicht; was darunter liegt, fällt weg:

```pycon
>>> time_on(Atom('0:00.1', 1)) == SECOND // 10, time_on(Atom('0.00000000000001', 1)), time_on(Atom('-0.00000000000001', 1))
(True, 0, 0)
```
