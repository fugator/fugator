---
type: rule
id: TRACK-07
title: "Die Nummer bleibt"
status: decided
decisions:
  - "[[ADR-0169]]"
implementation: "`tracked` in [[TRACK-08]]"
---
# TRACK-07 Die Nummer bleibt

> Solange ein Mensch in `bodies` steht, bleibt seine `id`.

Satz N7 zu P3 ([[ADR-0169]]). Daran erkennt ihn ein `for-each` mit `:key` wieder ([[EACH-16]]), auch wenn er sich bewegt und der Sensor ihn einmal an anderer Stelle nennt:

```pycon
>>> links, rechts = {'pelvis': (500, 0, 2000)}, {'pelvis': (-500, 0, 2000)}
>>> for bodies in tracked([[('A', links), ('B', rechts)], [('B', links), ('A', rechts)]]):
...     print([(b.fields[0][1], str(b.fields[1][1])) for b in bodies])
[(1, '(-0.5 0.0 2.0)'), (2, '(0.5 0.0 2.0)')]
[(1, '(0.5 0.0 2.0)'), (2, '(-0.5 0.0 2.0)')]
```

So zählt jede Person für sich, wie lange sie schon da ist:

```fuga clean value=[],[],[1],[2],[3|1],[4|2]
(Tracker koerper)
(for-each [b (port koerper bodies) :key b.id]
  (let [n (+ (prev n 0) 1)] n))
;; @ 2 koerper bodies [(Body :id 1 :pos (vec3 0.0 0.0 2.0) :head (vec3 0.0 0.625 2.0) :hand-left (vec3 -0.25 0.0 2.0) :hand-right (vec3 0.5 0.75 1.5))]
;; @ 6 koerper bodies [(Body :id 1 :pos (vec3 0.0 0.0 2.0) :head (vec3 0.0 0.625 2.0) :hand-left (vec3 -0.25 0.0 2.0) :hand-right (vec3 0.5 0.75 1.5)) (Body :id 2 :pos (vec3 0.0 0.0 2.0) :head (vec3 0.0 0.625 2.0) :hand-left (vec3 -0.25 0.0 2.0) :hand-right (vec3 0.5 0.75 1.5))]
```
