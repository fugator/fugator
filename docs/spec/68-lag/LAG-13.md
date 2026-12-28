---
type: rule
id: LAG-13
title: "`show` und das Drehbuch"
status: decided
decisions:
  - "[[ADR-0181]]"
implementation: "`lines_for` in [[72-sources]]; `level` rechnet der Host"
---
# LAG-13 `show` und das Drehbuch

> `show` rechnet wie jede Island auf dem Raster, und `level` kommt zu jedem Tick, den sie rechnet, über die Samples seit dem vorigen.

Satz R13 ([[ADR-0181]]). [[DEVICE-19]] sagt „zu jedem Tick von `show`, also 120-mal je Sekunde“; nach einem Hänger sind es weniger. [[DEVICE-18]] sagt schon „der Samples seit dem vorigen Wert“.

Eine Zeile des Drehbuchs, deren Tick ausfällt, gilt im nächsten gerechneten. Hier steht `show` ab ihrem Tick 2 für 0,2 Sekunden, und jemand schiebt in Tick 4 und in Tick 8 den Fader; beide Ticks fallen aus, und der erste danach ist Tick 14:

```pycon
>>> text = """(Control hell :default 0.0 :range [0 1])
... (control hell)
... ;; @ 2 show :stands 0.2
... ;; @ 4 hell 0.25
... ;; @ 8 hell 0.5"""
>>> island_values(text, 'main', 15)[11:]
[0.0, 0.0, 0.5, 0.5]
>>> [round(120 * k) for k in island_values(text.replace('(control hell)', '(seconds now)'), 'main', 3)]
[0, 2, 4]
```
