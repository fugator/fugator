---
type: rule
id: TRACK-02
title: "Body"
status: decided
decisions:
  - "[[ADR-0169]]"
---
# TRACK-02 Body

> Das Modul `input` der Bibliothek hat den Record `Body` mit den Feldern `id Int`, `pos Vec3`, `head Vec3`, `hand-left Vec3` und `hand-right Vec3`.

Satz N2 zu F1, Antwort A ([[ADR-0169]], Karte 1). Jeder in `bodies` ist ein `Body`. Wo ein Punkt im Raum auf der Wand liegt, sagt das Programm; hier ist die Wand 2,5 m hoch, und ihre Mitte liegt 25 cm über dem Sensor:

```fuga clean value=[],[],[[0.4000000059604645|0.4000000059604645]]
(Tracker koerper :api :azure-kinect)
(defop auf-der-wand [(h Vec3)] -> Vec2 :pure
  (vec2 (* 0.8 h.x) (* 0.8 (- h.y 0.25))))
(for-each [b (port koerper bodies)]
  (let [p (auf-der-wand b.hand-right)] [p.x p.y]))
;; @ 2 koerper bodies [(Body :id 1 :pos (vec3 0.0 0.0 2.0) :head (vec3 0.0 0.625 2.0) :hand-left (vec3 -0.25 0.0 2.0) :hand-right (vec3 0.5 0.75 1.5))]
```
```fuga finding=E-TYP-11@2
(Tracker koerper)
(for-each [b (port koerper bodies)] b.hand)
```
```fuga finding=E-TYP-04@1
(let [b (Body :id 1 :pos (vec3 0.0 0.0 2.0))] 1)
```

Ein eigener Record `Body` verdeckt ihn, wie bei `TouchPoint` ([[DEVICE-39]]):

```fuga clean value=7
(defrecord Body (n Int))
(let [b (Body :n 7)] b.n)
```

## Modell

```python
of_the_library('input', '(defrecord Body (id Int) (pos Vec3) (head Vec3) (hand-left Vec3) (hand-right Vec3))')
```
