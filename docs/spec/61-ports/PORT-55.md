---
type: rule
id: PORT-55
title: "Ein Event, das nicht gesendet wird"
status: decided
decisions:
  - "[[ADR-0162]]"
implementation: "`sent_on` in [[98-finite]]"
---
# PORT-55 Ein Event, das nicht gesendet wird

> Eine Nachricht an einen Event-Port, in der eine Zahl nicht endlich ist, wird nicht gesendet.

Satz N10 zu W3 ([[ADR-0162]]), wie [[DEVICE-99]] für Geräte: Ein Event hat keinen alten Wert, an dem sich ein Teil festhalten könnte. Ein Schlag mit der Stärke NaN ist kein Schlag, auch wenn sein anderes Feld gut ist:

```fuga clean value=[],[1.0],[],[3.0]
(defrecord Schlag (staerke Float) (nr Int))
(defisland a :tick 60 :out [(beat (Events Schlag))]
  (let [k (+ (prev k 0) 1)] (send (Schlag :staerke (if (= k 2) (/ 0.0 0.0) (float k)) :nr k) -> beat)))
(for-each [s (port a beat)] s.staerke)
```

Trägt die Nachricht nichts, geht sie wie sonst:

```fuga clean value=0,1,1
(defisland a :tick 60 :out [(e (Events Unit))] (send (nothing) -> e))
(count (port a e))
```
