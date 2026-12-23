---
type: rule
id: DEVICE-45
title: "ok? mit :timeout"
status: decided
decisions:
  - "[[ADR-0124]]"
implementation: "`eval_ok` in [[DEVICE-44]]"
---
# DEVICE-45 ok? mit :timeout

> Trägt ein Gerät `:timeout t`, ist `(ok? g)` auch falsch, solange seine letzte Nachricht älter als `t` Sekunden ist oder noch keine kam.

Satz N45 zu P19 ([[ADR-0124]]). So steht einmal oben, was „weg“ heißt. Vor der ersten Nachricht hat der Sensor noch nie gesprochen; in Tick 5 ist die Nachricht 4/60 s alt, also älter als 0,06 s:

```fuga clean value=false,false,true,true,true,false,false
(OscIn sensor :port 9000 :timeout 0.06
  :out [(abstand Float :init 3.0)])
(ok? sensor)
;; @ 2 sensor abstand 0.8
```

Genau so alt wie erlaubt ist noch nicht älter: 2/120 s in Tick 2 bei 1/60 s.

```fuga clean value=false,true,true,false
(OscIn sensor :port 9000 :timeout 0.025 :out [(n Int :init 0)])
(ok? sensor)
;; @ 1 sensor n 1
```
```fuga clean value=false,false,true,true
(OscIn sensor :port 9000 :timeout 2 :out [(n Int :init 0)])
(ok? sensor)
;; @ 2 sensor n 1
```
