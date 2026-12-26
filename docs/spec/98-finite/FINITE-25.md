---
type: rule
id: FINITE-25
title: "Eine Summe, die kein δ festlegt"
status: decided
decisions:
  - "[[ADR-0162]]"
implementation: "`handle_numbers` in [[DRAW-80]]"
---
# FINITE-25 Eine Summe, die kein δ festlegt

> Legt die Summe der Quadrate aus [[DRAW-80]] kein δ fest, ist δ 0.

Satz N50 zu P10 ([[ADR-0162]]). Liegt ein Eckpunkt so nah am Ende, dass sein Platz auf der Kurve genau das Ende ist, macht jedes δ die Summe gleich klein, und die Formel rechnet 0/0. Das Beispiel steht in [[DRAW-80]]: Dort gibt es an beiden Griffen die Breite 0.1, wie ohne einen Punkt dazwischen.

Ebenso, wo die Breite eines Eckpunkts nicht endlich ist; der Strich behält seine anderen Breiten:

```pycon
>>> k = run_ticks(read('''(defrecord Breit (pos Vec2) (width Float))
... (fit-curve [(Breit :pos (vec2 0.0 0.0) :width 0.5) (Breit :pos (vec2 1.0 1.0) :width (/ 1.0 0.0)) (Breit :pos (vec2 2.0 0.0) :width 0.5)] :tolerance 0.1)'''), 1, ())[0][0]
>>> [show_value(dict(v.fields)['width']) for v in k.vertices]
['0.5', '0.5', '0.5', '0.5']
```
