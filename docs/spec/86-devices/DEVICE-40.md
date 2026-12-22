---
type: rule
id: DEVICE-40
title: "Der letzte Wert bleibt"
status: decided
decisions:
  - "[[ADR-0124]]"
implementation: "`read_port` in [[61-ports]]"
---
# DEVICE-40 Der letzte Wert bleibt

> Ein Ausgang eines Geräts, der kein Event-Port ist, behält seinen letzten Wert, auch wenn das Gerät schweigt oder verschwindet.

Satz N40 zu NE1 Punkt 2 ([[ADR-0124]]). Was es beim Verschwinden als Letztes liefert, sagen [[DEVICE-42]] und [[DEVICE-43]]. Der Sensor ist ab Tick 3 weg, sein letzter Wert bleibt:

```fuga clean value=3.0,3.0,0.800000011920929,0.800000011920929,0.800000011920929
(OscIn sensor :port 9000 :out [(abstand Float :init 3.0)])
(port sensor abstand)
;; @ 2 sensor abstand 0.8
;; @ 4 sensor :gone
```
