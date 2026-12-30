---
type: rule
id: LAG-02
title: "Welche Ticks ausfallen"
status: decided
decisions:
  - "[[ADR-0181]]"
implementation: "`next_run` der `Clock` in [[60-islands]]"
---
# LAG-02 Welche Ticks ausfallen

> Bevor eine Island auf dem Raster einen Tick beginnt, lässt sie jeden fälligen Tick aus, dessen Zeit mehr als `:max-catchup` zurückliegt, nur den letzten fälligen nicht.

Satz R2 ([[ADR-0181]], Karte 1: „A: Eine Zehntelsekunde“). Eine Island mit 120 Hz steht ab ihrem Tick 12 für 0,2 Sekunden. Danach sind die Ticks 12 bis 36 fällig; 12 bis 23 liegen mehr als 0,1 Sekunden zurück und fallen aus, 24 bis 36 rechnet sie nach. Ein Zähler steht danach auf 25 statt auf 37.

Eine Island mit 10 Hz hat alle 0,1 Sekunden einen Tick. Steht sie von 0,25 bis 0,6 Sekunden, sind die Ticks 3 bis 6 fällig; 3 und 4 fallen aus, denn der Tick 5 liegt genau 0,1 Sekunden zurück und nicht mehr. Der letzte fällige fällt nie aus, sonst käme eine langsame Island bei jeder kleinen Verspätung um ihren Tick: Eine mit 5 Hz, die 0,15 Sekunden zu spät dran ist, rechnet ihn.

```pycon
>>> def gerechnet(kopf, zeile, ticks):
...     text = f"""(defisland welt {kopf} :out [(n Int :init 0)]
...       (let [n (+ (prev n 0) 1)] (send n -> n) [(/ (seconds now) 1.0) n]))
...     {zeile}"""
...     return [(round(zeit * float(kopf.split()[1])), n) for zeit, n in island_values(text, 'welt', ticks)]
>>> gerechnet(':tick 120', ';; @ 12 :stands 0.2', 26)[11:14]
[(11, 12), (24, 13), (25, 14)]
>>> gerechnet(':tick 120', ';; @ 12 :stands 0.2', 26)[-2:]
[(36, 25), (37, 26)]
>>> gerechnet(':tick 120 :max-catchup 1.0', ';; @ 12 :stands 0.2', 38)[-2:]
[(36, 37), (37, 38)]
>>> gerechnet(':tick 120 :max-catchup 0.0', ';; @ 12 :stands 0.2', 14)[-3:]
[(11, 12), (36, 13), (37, 14)]
>>> gerechnet(':tick 10', ';; @ 30 :stands 0.35', 6)
[(0, 1), (1, 2), (2, 3), (5, 4), (6, 5), (7, 6)]
>>> gerechnet(':tick 5', ';; @ 24 :stands 0.15', 3)
[(0, 1), (1, 2), (2, 3)]
>>> gerechnet(':tick 5 :max-catchup 0', ';; @ 24 :stands 0.15', 3)
[(0, 1), (1, 2), (2, 3)]
```
