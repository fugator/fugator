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

Satz N40 zu NE1 Punkt 2 ([[ADR-0124]]). Was es beim Verschwinden als Letztes liefert, sagen [[DEVICE-42]], [[DEVICE-43]] und für einen `Tracker` [[TRACK-11]]. Der Sensor ist ab Tick 3 weg, sein letzter Wert bleibt:

```fuga clean value=3.0,3.0,0.800000011920929,0.800000011920929,0.800000011920929
(OscIn sensor :port 9000 :out [(abstand Float :init 3.0)])
(port sensor abstand)
;; @ 2 sensor abstand 0.8
;; @ 4 sensor :gone
```

So probt man die Installation aus [[SZ-05]] zu Hause: Nach 2 Sekunden steht jemand davor, nach 5 geht die Person, nach 7,5 fällt der Sensor aus. `main` erfährt es im Tick nach 120, 300 und 450:

```pycon
>>> probe = '''(OscIn sensor :port 9000 :out [(abstand Float :init 3.0)])
... [(if (< (port sensor abstand) 1.0) 1 0) (if (ok? sensor) 1 0)]
... ;; @ 240 sensor abstand 0.8
... ;; @ 600 sensor abstand 2.5
... ;; @ 900 sensor :gone'''
>>> werte = [show_value(v) for v, e in run_session(probe, 453)]
>>> [werte[k] for k in (0, 120, 121, 300, 301, 450, 451)]
['[0|1]', '[0|1]', '[1|1]', '[1|1]', '[0|1]', '[0|1]', '[0|0]']
```
