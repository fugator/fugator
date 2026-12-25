---
type: rule
id: TRACK-09
title: "Die Reihenfolge der Leute"
status: decided
decisions:
  - "[[ADR-0169]]"
implementation: "`tracked` in [[TRACK-08]]"
---
# TRACK-09 Die Reihenfolge der Leute

> `bodies` ist nach `id` geordnet, die kleinste zuerst.

Satz N9 zu P3 ([[ADR-0169]]). In welcher Folge der Sensor die Leute nennt, ist gleich. Ein Programm, das mit `first` einem Menschen folgt, springt so nicht zu einem anderen, wenn sich zwei aneinander vorbeibewegen oder jemand Neues dazukommt. Kommt aber jemand mit einer kleineren Nummer zurück, den der Sensor wiedererkennt ([[TRACK-08]]), steht er wieder vorn, und das Bild springt zu ihm; soll es bei der Person bleiben, merkt sich das Programm ihre `id`.

```pycon
>>> da = {'pelvis': (0, 0, 2000)}
>>> [[b.fields[0][1] for b in bodies] for bodies in tracked([[('A', da)], [('C', da), ('B', da), ('A', da)], [('B', da), ('C', da)]])]
[[1], [1, 2, 3], [2, 3]]
```

Das Bild folgt der 1, dann der 2, weil die 1 kurz fort ist, und dann wieder der 1:

```fuga clean value=0,1,2,1
(Tracker koerper)
(or-else (first (for-each [b (port koerper bodies)] b.id)) 0)
;; @ 1 koerper bodies [(Body :id 1 :pos (vec3 0.0 0.0 2.0) :head (vec3 0.0 0.625 2.0) :hand-left (vec3 -0.25 0.0 2.0) :hand-right (vec3 0.5 0.75 1.5)) (Body :id 2 :pos (vec3 1.0 0.0 2.0) :head (vec3 1.0 0.625 2.0) :hand-left (vec3 0.75 0.0 2.0) :hand-right (vec3 1.5 0.75 1.5))]
;; @ 3 koerper bodies [(Body :id 2 :pos (vec3 1.0 0.0 2.0) :head (vec3 1.0 0.625 2.0) :hand-left (vec3 0.75 0.0 2.0) :hand-right (vec3 1.5 0.75 1.5))]
;; @ 5 koerper bodies [(Body :id 1 :pos (vec3 0.0 0.0 2.0) :head (vec3 0.0 0.625 2.0) :hand-left (vec3 -0.25 0.0 2.0) :hand-right (vec3 0.5 0.75 1.5)) (Body :id 2 :pos (vec3 1.0 0.0 2.0) :head (vec3 1.0 0.625 2.0) :hand-left (vec3 0.75 0.0 2.0) :hand-right (vec3 1.5 0.75 1.5))]
```
