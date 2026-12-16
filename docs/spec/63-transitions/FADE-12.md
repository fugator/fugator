---
type: rule
id: FADE-12
title: "Ein Fall ohne Zweig"
status: decided
decisions:
  - "[[ADR-0070]]"
implementation: "`fading` in [[FADE-21]]"
---
# FADE-12 Ein Fall ohne Zweig

> Hat ein Fall ohne Zweig ein Gewicht über 0, hat `xfade` in diesem Tick keinen Wert, und `check` führt die fehlenden Fälle als unfertig.

Aus P3 ([[ADR-0070]]), wie [[MATCH-06]] und [[MATCH-07]]: Ein `xfade` ohne Zweig für jeden Fall ist kein Fehler. Welche Fälle Gewichte bekommen, weiß der Prüfer nicht; wie bei `match` hält das Modell schon am Text an (Kasten `holes` in [[58-match]]):

```fuga clean open=holes
(defenum Look (Hell) (Dunkel))
(let [t (+ (prev t 0) 1)
      l (if (< t 3) (Hell) (Dunkel))]
  (xfade l :time 0.06666667 ((Hell) 1.0)))
```
