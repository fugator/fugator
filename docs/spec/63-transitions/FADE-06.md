---
type: rule
id: FADE-06
title: "Ein Wert ist das Gewicht 1"
status: decided
decisions:
  - "[[ADR-0070]]"
implementation: "`eval_xfade` in [[63-transitions]]: ohne `:time` ein Eintrag mit dem Gewicht 1.0"
---
# FADE-06 Ein Wert ist das Gewicht 1

> Ist das erste Argument von `xfade` ein Wert des Enums, zählt er als Gewicht 1 auf seinem Fall.

Die Antwort A auf Karte 1 ([[ADR-0070]], F1). Dann wählt `xfade` hart wie ein `match`:

```fuga clean value=1.0,1.0,0.25,0.25
(defenum Look (Hell) (Dunkel))
(let [t (+ (prev t 0) 1)
      l (if (< t 3) (Hell) (Dunkel))]
  (xfade l ((Hell) 1.0) ((Dunkel) 0.25)))
```

Ohne `:time` hat es keinen Zustand und darf in einem `fn` stehen ([[FADE-37]]):

```fuga clean value=1.0,1.0,0.25,0.25
(defenum Look (Hell) (Dunkel))
(let [t (+ (prev t 0) 1)
      l (if (< t 3) (Hell) (Dunkel))]
  (let [f (fn [x] (xfade x ((Hell) 1.0) ((Dunkel) 0.25)))]
    (f l)))
```
