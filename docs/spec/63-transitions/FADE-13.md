---
type: rule
id: FADE-13
title: "Ein Zweig rechnet, solange sein Gewicht über 0 liegt"
status: decided
source: "kern 8 Nr. 2 (W9 Regel 3)"
decisions:
  - "[[ADR-0070]]"
implementation: "`eval_xfade` in [[63-transitions]]: Ein Zweig mit Eintrag rechnet, einer ohne nicht"
---
# FADE-13 Ein Zweig rechnet, solange sein Gewicht über 0 liegt

> Ein Zweig rechnet, solange sein Gewicht über 0 liegt

Aus kern 8 Nr. 2, wörtlich ([[ADR-0070]], Z1.4). `zaehler` zählt, solange der Zweig von `(Hell)` rechnet; mit `:time 0.06666667` ist jeder Schritt in `main` 0.25 ([[FADE-29]]). Im dritten Tick ist das Mittel `(lerp 3.0 0.0 0.25)` = 2.25; im sechsten hat `(Hell)` das Gewicht 0, und `zaehler` läuft nicht mehr:

```fuga clean value=1.0,2.0,2.25,2.0,1.25,0.0
(defenum Look (Hell) (Dunkel))
(defop zaehler [] -> Float (let [z (+ (prev z 0.0) 1.0)] z))
(let [t (+ (prev t 0) 1)
      l (if (< t 3) (Hell) (Dunkel))]
  (xfade l :time 0.06666667 ((Hell) (zaehler)) ((Dunkel) 0.0)))
```
