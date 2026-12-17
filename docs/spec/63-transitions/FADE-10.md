---
type: rule
id: FADE-10
title: "Welcher Zweig einen Eintrag bekommt"
status: decided
decisions:
  - "[[ADR-0070]]"
implementation: "`eval_xfade` und `weight_of` in [[63-transitions]]"
---
# FADE-10 Welcher Zweig einen Eintrag bekommt

> Ein Eintrag gehört zum ersten Zweig, dessen Muster seinen Wert trifft, und das Gewicht eines Zweigs ist die Summe seiner Einträge.

Aus P2 ([[ADR-0070]]), wie bei `match` ([[MATCH-03]]). Ein Zweig ohne Eintrag läuft nicht ([[FADE-13]]). Im fünften Tick bekommt `_` die Einträge von `(B)` und `(C)`, zusammen 0.6666667; mit `:time 0.06666667` ist jeder Schritt in `main` 0.25 ([[FADE-29]]):

```fuga clean value=1.0,1.0,1.5,2.0,2.3333332538604736,3.0,3.0
(defenum Drei (A) (B) (C))
(let [t (+ (prev t 0) 1)
      d (if (< t 3) (A) (if (< t 5) (B) (C)))]
  (xfade d :time 0.06666667 ((A) 1.0) (_ 3.0)))
```

Trifft ein späterer Zweig denselben Fall, bekommt er nichts:

```fuga clean value=0.25
(defenum Look (Hell) (Dunkel))
(xfade (Dunkel) ((Hell) 1.0) ((Dunkel) 0.25) (_ 3.0))
```
