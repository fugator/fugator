---
type: rule
id: SCORE-16
title: "`play` braucht Lerp"
status: decided
decisions:
  - "[[ADR-0195]]"
diagnostic: E-TYP-12
implementation: "`score_signature` in [[SCORE-12]] verlangt `Lerp`"
---
# SCORE-16 `play` braucht Lerp

> Hat der Typ, den `f` und `x` geben, kein `Lerp`, ist das `play` `E-TYP-12`.

Aus dem Dokument des Pakets ([[ADR-0195]]), wie an `xfade` ([[FADE-20]]). Ob ein Clip blendet, weiß der Prüfer hier nicht, denn die Partitur entsteht im Lauf:

```fuga finding=E-TYP-12@1
(play (score [(clip 1 (seconds 0))]) (seconds 1) (fn [x t] true) :else false)
```

Wer etwas anderes als eine Zahl, eine Farbe oder ein Bild braucht, fragt `score-at`:

```fuga clean value=true
(match (score-at (score [(clip 1 (seconds 0))]) (seconds 1)) ((Some c) (= c.what 1)) (_ false))
```

Ein Bild geht, denn ein Raster hat `Lerp` ([[FADE-52]]):

```fuga clean value=2x1[1.0;1.0] size=2x1
(play (score [(clip 2.0 (seconds 0) :fade-in (seconds 2))]) (seconds 1)
      (fn [x t] (generate (rel 1.0) (fn [p] x))) :else (generate (rel 1.0) (fn [p] 0.0)))
```

Weil `play` mischen kann, müssen beide gleich groß sein ([[RASTER-22]]), auch hinter einem Namen und auch, wenn in der Partitur gerade nichts blendet:

```fuga finding=E-GROESSE-01@2 size=2x1
(let [f (fn [x t] (generate (rel 1.0) (fn [p] x)))
      v (play (score [(clip 2.0 (seconds 0))]) (seconds 1) f :else (generate (rel 0.5) (fn [p] 0.0)))]
  v)
```
