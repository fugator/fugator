---
type: rule
id: DEVICE-32
title: "Was Touch liefert"
status: decided
decisions:
  - "[[ADR-0124]]"
implementation: "`DEVICES` in [[86-devices]]"
---
# DEVICE-32 Was Touch liefert

> Ein Gerät der Art `Touch` hat die Ausgänge `pressed` und `released` vom Typ `(Events TouchPoint)` und `held` vom Typ `(List TouchPoint)`.

Satz N32 zu P5 ([[ADR-0124]]).

```fuga clean value=0.0,0.5,0.0
(Touch tisch)
(let [xs (for-each [t (port tisch held)] t.pos.x)] (fold 0.0 xs (fn [a b] (+ a b))))
;; @ 1 tisch pressed (TouchPoint :id 1 :pos (vec2 0.5 0.25))
;; @ 1 tisch held [(TouchPoint :id 1 :pos (vec2 0.5 0.25))]
;; @ 3 tisch released (TouchPoint :id 1 :pos (vec2 0.5 0.25))
;; @ 3 tisch held (list TouchPoint)
```
