---
type: rule
id: FADE-03
title: "Kein stiller Morph"
status: decided
source: "W9 Regel 5"
decisions:
  - "[[ADR-0070]]"
implementation: "`eval_xfade` in [[63-transitions]]: Jeder Zweig rechnet für sich, gemischt werden nur ihre Werte ([[FADE-17]])"
---
# FADE-03 Kein stiller Morph

> Kein stiller Morph: Der Compiler ersetzt eine Überblendung nie durch Interpolation der Argumente.

W9 Regel 5 ([[ADR-0070]], Z1.15); kern 8 Nr. 5 sagt es ohne die ersten Worte. `quadrat` rechnet in jedem Zweig für sich, und das Mittel mischt die Ergebnisse. Mit `:time 0.033333335` ist jeder Schritt in `main` 0.5; im dritten Tick haben beide Zweige das Gewicht 0.5, und der Wert ist `(lerp 1.0 9.0 0.5)` = 5.0, nicht `(quadrat 2.0)` = 4.0:

```fuga clean value=1.0,1.0,5.0,9.0
(defenum Stufe (Eins) (Drei))
(defop quadrat [(x Float)] -> Float (* x x))
(let [t (+ (prev t 0) 1)
      s (if (< t 3) (Eins) (Drei))]
  (xfade s :time 0.033333335 ((Eins) (quadrat 1.0)) ((Drei) (quadrat 3.0))))
```
