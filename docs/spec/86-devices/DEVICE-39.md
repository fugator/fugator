---
type: rule
id: DEVICE-39
title: "ControlChange und TouchPoint"
status: decided
decisions:
  - "[[ADR-0124]]"
---
# DEVICE-39 ControlChange und TouchPoint

> Das Modul `input` der Bibliothek hat die Records `ControlChange` mit den Feldern `number Int` und `value Float` und `TouchPoint` mit den Feldern `id Int` und `pos Vec2`.

Satz N39 zu P5, P7 ([[ADR-0124]]).

```fuga clean value=0.75
(let [c (ControlChange :number 7 :value 0.75)] c.value)
```
```fuga clean value=0.25
(let [t (TouchPoint :id 1 :pos (vec2 0.5 0.25))] t.pos.y)
```
```fuga finding=E-TYP-04@1
(let [c (ControlChange :number 7)] 1)
```
```fuga finding=E-AUFRUF-02@1
(let [c ControlChange] 1)
```
```fuga clean value=7
(defrecord TouchPoint (n Int))
(let [t (TouchPoint :n 7)] t.n)
```
```fuga clean value=8
(use input :as in)
(defrecord TouchPoint (n Int))
(let [t (TouchPoint :n 7) finger (in/TouchPoint :id 1 :pos (vec2 0.5 0.5))] (+ t.n finger.id))
```

## Modell

```python
of_the_library('input', '''
(defrecord ControlChange (number Int) (value Float))
(defrecord TouchPoint (id Int) (pos Vec2))
''')
```
