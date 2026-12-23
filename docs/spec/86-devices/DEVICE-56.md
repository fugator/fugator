---
type: rule
id: DEVICE-56
title: "Nach einem Neustart"
status: decided
decisions:
  - "[[ADR-0124]]"
implementation: "`begin` in [[65-stored]]: Ein neuer Lauf beginnt ohne Nachrichten"
---
# DEVICE-56 Nach einem Neustart

> Nach einem Neustart hat ein Gerät noch nichts geliefert.

Satz N56 zu P9 ([[ADR-0124]]). `ready?` ist also falsch, `age` zählt neu, und bis zum ersten Wert gilt `:init`. Hier beginnt der Host nach zwei Ticks neu:

```fuga value=0,2,0,2,4
(OscIn sensor :port 9000 :out [(abstand Float :init 3.0)])
(round-int (* 120.0 (seconds (age sensor))))
;; === restart 2
```
```pycon
>>> text = '(OscIn s :port 9000 :out [(x Float :init 3.0)])\n[(port s x) (if (ready? s) 1.0 0.0)]'
>>> s = begin(read(text), {}, text=text + '\n;; @ 1 s x 0.5')
>>> last = []
>>> while s.done['main'] < 2:
...     last = [show_value(v) for n, v, e in next_instant(s.islands, s.cells, s.done) if n == 'main'] or last
>>> last
['[0.5|1.0]']
>>> s = restart(s, read(text), False)
>>> [show_value(v) for n, v, e in next_instant(s.islands, s.cells, s.done) if n == 'main']
['[3.0|0.0]']
```
