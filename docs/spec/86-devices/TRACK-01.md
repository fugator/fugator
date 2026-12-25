---
type: rule
id: TRACK-01
title: "Was ein Tracker liefert"
status: decided
decisions:
  - "[[ADR-0169]]"
implementation: "`MORE_DEVICES` in [[86-devices]]"
---
# TRACK-01 Was ein Tracker liefert

> Ein Gerät der Art `Tracker` hat einen Ausgang `bodies` vom Typ `(List Body)`.

Satz N1 zu W1 ([[ADR-0169]]). Ein Tracker verfolgt die Leute vor einer Kamera. `bodies` ist ein Wert, kein Event-Port: Die Liste sagt, wer jetzt da ist, und bleibt zwischen zwei Messungen stehen ([[DEVICE-40]]). Wer kommt, merkt ein Programm an `(entered?)` in einem `for-each` mit `:key`, wer geht, an `alive` von `retain` ([[FADE-42]]).

```fuga clean value=0,0,1,1
(Tracker koerper :api :azure-kinect)
(count (port koerper bodies))
;; @ 2 koerper bodies [(Body :id 1 :pos (vec3 0.0 0.0 2.0) :head (vec3 0.0 0.625 2.0) :hand-left (vec3 -0.25 0.0 2.0) :hand-right (vec3 0.5 0.75 1.5))]
```

Eine andere Island liest die Liste an einem Eingang ([[SRC-02]]):

```fuga clean value=0,0,0,1
(Tracker koerper)
(defisland foyer :tick 60 :in [(bodies (List Body) :from koerper)] :out [(n Int :init 0)] (send (count bodies) -> n))
(port foyer n)
;; @ 2 koerper bodies [(Body :id 1 :pos (vec3 0.0 0.0 2.0) :head (vec3 0.0 0.625 2.0) :hand-left (vec3 -0.25 0.0 2.0) :hand-right (vec3 0.5 0.75 1.5))]
```

Einen Ausgang für Events hat er nicht. Eine Matte, die Tritte meldet, ist ein Sensor und kein Tracker; ihre Lagen kommen über OSC:

```fuga finding=E-PORT-03@2
(Tracker matte :api :floor)
(count (port matte tritte))
```
```fuga clean value=0,1,0
(OscIn matte :port 9000 :out [(tritte (Events Vec2) :at "/tritt")])
(count (port matte tritte))
;; @ 1 matte tritte (vec2 0.5 0.25)
```
