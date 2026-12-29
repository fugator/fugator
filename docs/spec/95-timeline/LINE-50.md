---
type: rule
id: LINE-50
title: "Blenden braucht Lerp"
status: decided
decisions:
  - "[[ADR-0195]]"
diagnostic: E-TYP-12
implementation: "`track_typed` in [[95-timeline]]"
---
# LINE-50 Blenden braucht Lerp

> Blendet ein `Clip` einer Spur, die `track` liest, und hat ihr Typ kein `Lerp`, ist es `E-TYP-12`.

Aus dem Dokument des Pakets ([[ADR-0195]]), wie an `xfade` ([[FADE-20]]).

```fuga finding=E-TYP-12@2
(Timeline stueck (Track an (Clip (fn [t] true) 0:00 :until 0:03 :fade-out 1.0)))
(track stueck.an (seconds 5.0) :else false)
```

```fuga clean value=false
(Timeline stueck (Track an (Clip (fn [t] true) 0:00 :until 0:03)))
(track stueck.an (seconds 5.0) :else false)
```

Eine Kurve an einem `Key`, dessen Wert springt, ändert dagegen nur nichts ([[LINE-13]]). An einem Raster mischt `Lerp` jeden Texel, wie `xfade` ([[FADE-52]]); darum müssen alle gleich groß sein ([[RASTER-22]]):

```fuga clean value=2x1[1.0;1.0] size=2x1
(Timeline stueck (Track v (Clip (fn [t] (generate (rel 1.0) (fn [p] 2.0))) 0:00 :fade-in 2.0)))
(track stueck.v (seconds 1.0) :else (generate (rel 1.0) (fn [p] 0.0)))
```

```fuga finding=E-GROESSE-01@2 size=2x1
(Timeline stueck (Track v (Clip (fn [t] (generate (rel 1.0) (fn [p] 2.0))) 0:00 :fade-in 2.0)))
(track stueck.v (seconds 1.0) :else (generate (rel 0.5) (fn [p] 0.0)))
```

Blendet kein `Clip` der Spur, mischt nichts, und jeder gibt sein Raster, wie es ist:

```fuga clean value=1x1[0.0] size=2x1
(Timeline stueck (Track v (Clip (fn [t] (generate (rel 1.0) (fn [p] 2.0))) 0:02)))
(track stueck.v (seconds 1.0) :else (generate (rel 0.5) (fn [p] 0.0)))
```
