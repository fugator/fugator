---
type: rule
id: DEVICE-12
title: "Argumente, die nicht passen"
status: decided
decisions:
  - "[[ADR-0124]]"
implementation: "`all_filled` in [[DEVICE-11]]"
---
# DEVICE-12 Argumente, die nicht passen

> Passen die Argumente einer Nachricht nicht an den Typ des Eintrags, liefert das Gerät nichts.

Satz N12 zu P2 ([[ADR-0124]]). Der letzte Wert bleibt, und die Nachricht ist auch kein Lebenszeichen ([[DEVICE-16]]). `1.5` passt nicht an `Int`:

```pycon
>>> a, = read('(OscIn a :port 9000 :out [(x Float :init 0.0) (n Int :init 0) (v Vec2 :init (vec2 0.0 0.0)) (vs (List Vec2) :init (list Vec2))])')
>>> delivered([a], '/x', ['kaputt']), delivered([a], '/x', []), delivered([a], '/x', [0.5, 0.5])
([], [], [])
>>> delivered([a], '/n', [1.5]), delivered([a], '/n', [True]), delivered([a], '/v', [0.5]), delivered([a], '/vs', [0.5, 0.5, 0.5])
([], [], [], [])
```

Auch eine ganze Zahl außerhalb von 32 Bit passt nicht an `Int` ([[NUM-01]]); OSC schickt sie mit 64 Bit, eine Zeile von `Serial` schreibt sie aus:

```pycon
>>> a, = read('(OscIn a :port 9000 :out [(n Int :init 0)])')
>>> [delivered([a], '/n', [n]) for n in (2147483647, 2147483648, -2147483648, -2147483649)]
[[('n', 2147483647)], [], [('n', -2147483648)], []]
>>> zaehler, = read('(Serial z :device "COM3" :out [(n Int :init 0) (x Float :init 0.0)])')
>>> line_delivered(zaehler, '2147483647 1'), line_delivered(zaehler, '2147483648 1'), line_delivered(zaehler, '7 2147483648')
([('n', 2147483647), ('x', 1.0)], [], [('n', 7), ('x', 2147483648.0)])
```
