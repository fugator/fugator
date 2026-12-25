---
type: rule
id: TRACK-10
title: "Bevor der Sensor etwas meldet"
status: decided
decisions:
  - "[[ADR-0169]]"
implementation: "`MORE_DEVICES` in [[86-devices]]"
---
# TRACK-10 Bevor der Sensor etwas meldet

> Vor der ersten Nachricht ist `bodies` leer.

Satz N10 zu P5 ([[ADR-0169]]), wie `held` in [[DEVICE-37]]. Ein `:init` am Leser braucht es nicht; steht dort eines, gilt es ([[PORT-07]]).

```fuga clean value=0,0
(Tracker koerper)
(count (port koerper bodies))
```
```fuga clean value=1,1,0
(Tracker koerper)
(count (port koerper bodies :init [(Body :id 1 :pos (vec3 0.0 0.0 2.0) :head (vec3 0.0 0.625 2.0) :hand-left (vec3 -0.25 0.0 2.0) :hand-right (vec3 0.5 0.75 1.5))]))
;; @ 2 koerper bodies (list Body)
```
