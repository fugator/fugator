---
type: rule
id: FADE-24
title: "`:freeze` oder `:reset`"
status: decided
source: "W9 Regel 3"
decisions:
  - "[[ADR-0070]]"
implementation: "`resets` und `in_branch` in [[63-transitions]]"
---
# FADE-24 `:freeze` oder `:reset`

> `:inactive :freeze` (Standard) oder `:reset`

Aus W9 Regel 3 ([[ADR-0070]], Z1.7); kern 8 Nr. 2 sagt „`:inactive :freeze` ist Standard, `:reset` die Alternative“. `s` ist `(A)` in den Ticks 1 und 2, `(B)` in 3 und 4 und danach wieder `(A)`. Unter `:freeze` zählt `zaehler` im fünften Tick weiter, wo er stand ([[FADE-26]]):

```fuga clean value=1.0,2.0,0.0,0.0,3.0,4.0
(defenum Seite (A) (B))
(defop zaehler [] -> Float (let [z (+ (prev z 0.0) 1.0)] z))
(let [t (+ (prev t 0) 1)
      s (if (< t 3) (A) (if (< t 5) (B) (A)))]
  (xfade s ((A) (zaehler)) ((B) 0.0)))
```

Unter `:reset` beginnt er von vorn ([[FADE-25]]):

```fuga clean value=1.0,2.0,0.0,0.0,1.0,2.0
(defenum Seite (A) (B))
(defop zaehler [] -> Float (let [z (+ (prev z 0.0) 1.0)] z))
(let [t (+ (prev t 0) 1)
      s (if (< t 3) (A) (if (< t 5) (B) (A)))]
  (xfade s :inactive :reset ((A) (zaehler)) ((B) 0.0)))
```
