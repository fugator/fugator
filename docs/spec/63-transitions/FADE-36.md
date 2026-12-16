---
type: rule
id: FADE-36
title: "Nur der Payload ändert sich"
status: decided
decisions:
  - "[[ADR-0070]]"
implementation: "`timed` in [[FADE-29]]"
---
# FADE-36 Nur der Payload ändert sich

> Ändert sich nur der Payload, bleibt das Gewicht des Falls, und `xfade` gibt den neuen Wert.

Aus P6 ([[ADR-0070]]). Eine Blende zwischen zwei Payloads desselben Falls gibt es nicht; Gewichte entstehen nur aus einem springenden Wert, je Fall (W9 Regel 3), und gleiten ist Sache der Controls (W9 Regel 2):

```fuga clean value=0.800000011920929,0.800000011920929,0.30000001192092896,0.30000001192092896
(defenum Licht (Farbe Float) (Schwarz))
(let [t (+ (prev t 0) 1)
      m (if (< t 3) (Farbe 0.8) (Farbe 0.3))]
  (xfade m :time 0.06666667 ((Farbe c) c) ((Schwarz) 0.0)))
```
