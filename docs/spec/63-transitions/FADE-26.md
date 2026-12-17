---
type: rule
id: FADE-26
title: "Unter `:freeze` steht der Zweig"
status: decided
decisions:
  - "[[ADR-0070]]"
implementation: "`eval_xfade` in [[63-transitions]]: ein Zweig, der nicht läuft, schreibt keine Zelle, und seine Zellen bleiben ([[TICK-02]])"
---
# FADE-26 Unter `:freeze` steht der Zweig

> Unter `:freeze` behält ein Zweig, der nicht läuft, seinen Zustand und macht dort weiter, wo er stand.

Z3 ([[ADR-0070]]), aus kern 7 Nr. 10 („Pause (die Zeit steht)“) mit der Umschreibung auf ein `if` pro Zweig ([[FADE-15]]). Wie unter [[FADE-25]], aber unter `:freeze`: Im achten Tick zählt `zaehler` bei 6 weiter, im neunten bei 7:

```fuga clean value=1.0,2.0,2.25,2.0,1.25,0.0,0.0,1.5,3.5
(defenum Seite (A) (B))
(defop zaehler [] -> Float (let [z (+ (prev z 0.0) 1.0)] z))
(let [t (+ (prev t 0) 1)
      s (if (< t 3) (A) (if (< t 8) (B) (A)))]
  (xfade s :time 0.06666667 ((A) (zaehler)) ((B) 0.0)))
```
