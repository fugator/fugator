---
type: rule
id: FADE-35
title: "Der letzte Wert je Fall"
status: decided
decisions:
  - "[[ADR-0070]]"
implementation: "`timed` in [[FADE-29]]"
---
# FADE-35 Der letzte Wert je Fall

> Der Operator hinter `:time` hält je Fall den letzten Wert, den er von diesem Fall bekam.

Aus P4 und F1 A ([[ADR-0070]]). `m` ist `(Farbe 0.8)` im ersten Tick, `(Farbe 0.4)` im zweiten und danach `(Schwarz)`; ausgeblendet wird der letzte Wert, 0.4:

```fuga clean value=0.800000011920929,0.4000000059604645,0.30000001192092896,0.20000000298023224,0.10000000149011612
(defenum Licht (Farbe Float) (Schwarz))
(let [t (+ (prev t 0) 1)
      m (if (< t 2) (Farbe 0.8) (if (< t 3) (Farbe 0.4) (Schwarz)))]
  (xfade m :time 0.06666667 ((Farbe c) c) ((Schwarz) 0.0)))
```

Eine Zahl, die nicht endlich ist, hält er nicht ([[STATE-43]]). `m` ist 0.8, NaN und danach `(Schwarz)`; ausgeblendet wird 0.8:

```fuga clean value=0.800000011920929,NaN,0.6000000238418579,0.4000000059604645,0.20000000298023224
(defenum Licht (Farbe Float) (Schwarz))
(let [t (+ (prev t 0) 1)
      m (if (< t 3) (Farbe (if (= t 2) (/ 0.0 0.0) 0.8)) (Schwarz))]
  (xfade m :time 0.06666667 ((Farbe c) c) ((Schwarz) 0.0)))
```
