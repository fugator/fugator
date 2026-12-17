---
type: rule
id: FADE-09
title: "Der Payload wird gehalten"
status: decided
source: "kern 8 Nr. 2 (W9 Regel 3)"
decisions:
  - "[[ADR-0070]]"
implementation: "`timed` in [[FADE-29]]"
---
# FADE-09 Der Payload wird gehalten

> der Payload eines ausblendenden Zweigs wird gehalten

Aus kern 8 Nr. 2, wörtlich ([[ADR-0070]], Z1.6); wer ihn hält, sagt [[FADE-08]]. Ohne `:time` blendet nichts aus, und es gibt nichts zu halten:

```fuga clean value=0.800000011920929,0.800000011920929,0.0,0.0
(defenum Licht (Farbe Float) (Schwarz))
(let [t (+ (prev t 0) 1)
      m (if (< t 3) (Farbe 0.8) (Schwarz))]
  (xfade m ((Farbe c) c) ((Schwarz) 0.0)))
```

Mit `:time` ist `c` im Zweig von `(Farbe c)` der Payload, den der Operator zuletzt von diesem Fall bekam ([[FADE-35]]). Hier ist er im zweiten Tick 1.0; ab dem dritten blendet der Zweig aus, und `c` bleibt 1.0, bis sein Gewicht 0 ist:

```fuga clean value=0.5,1.0,0.75,0.5,0.25,0.0
(defenum Licht (Farbe Float) (Schwarz))
(let [t (+ (prev t 0) 1)
      m (if (< t 2) (Farbe 0.5) (if (< t 3) (Farbe 1.0) (Schwarz)))]
  (xfade m :time 0.06666667 ((Farbe c) c) ((Schwarz) 0.0)))
```
