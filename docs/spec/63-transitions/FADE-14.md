---
type: rule
id: FADE-14
title: "Ein Zweig mit dem Gewicht 0 läuft nicht"
status: decided
decisions:
  - "[[ADR-0070]]"
implementation: "`eval_xfade` in [[63-transitions]]: `in_branch` läuft nur für einen Zweig mit Eintrag"
---
# FADE-14 Ein Zweig mit dem Gewicht 0 läuft nicht

> Ein Zweig mit dem Gewicht 0 läuft nicht, auch nicht seine Bedingungen und Aufrufe.

Z2 ([[ADR-0070]]), aus W9 Regel 3 und [[IF-02]]. `s` ist `(A)` in den Ticks 1 und 2, `(B)` in 3 und 4 und danach wieder `(A)`. In den Ticks 3 und 4 läuft `zaehler` nicht, und im fünften zählt er weiter, wo er stand:

```fuga clean value=1.0,2.0,0.0,0.0,3.0,4.0
(defenum Seite (A) (B))
(defop zaehler [] -> Float (let [z (+ (prev z 0.0) 1.0)] z))
(let [t (+ (prev t 0) 1)
      s (if (< t 3) (A) (if (< t 5) (B) (A)))]
  (xfade s ((A) (zaehler)) ((B) 0.0)))
```
