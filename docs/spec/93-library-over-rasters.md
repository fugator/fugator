---
type: chapter
title: "Namen der Bibliothek über Rastern"
status: draft
date: 2026-12-23
needs:
  - "[[83-state-operators]]"
  - "[[84-own-signs]]"
---
# Namen der Bibliothek über Rastern

Die Namen der Bibliothek, die rein sind und nur Texel-Typen nehmen und geben, rechnen über Bilder Texel für Texel, wie `+`, `*` und jeder eigene Texel-Operator ([[RASTER-30]]). Das Kapitel steht hinter allen Kapiteln der Bibliothek, weil es ihre Namen an einer Stelle hebt: Es nimmt die Typen und die Rechnung, die jeder Name über einzelnen Werten hat, und legt beide über die Texel. Ein Name, der später dazukommt, gehört in die Liste `OVER_RASTERS`, wenn der Satz auf ihn passt.

Es sind `>`, `<=`, `>=`, `not=`, `and`, `or`, `min`, `max`, `clamp`, `abs`, `sqrt`, `floor`, `ceil`, `round`, `fract`, `floor-int`, `ceil-int`, `round-int`, `int`, `float`, `vec2`, `vec3`, `ivec2`, `ivec3`, `rgb`, `rgba`, `dot`, `length`, `distance`, `normalize`, `over`, `hash`, `hash-float`, `random`, `random2` und `random3`, dazu aus [[78-math]] die Funktionen, das Rauschen und die Farboperatoren und aus [[83-state-operators]] `ease-in`, `ease-out` und `ease-in-out`. `+`, `-`, `*`, `/`, `=`, `<`, `not`, `mod` und `select` heben ihre eigenen Regeln ([[RASTER-30]]). Nicht dabei ist, was eine Liste, eine `Option`, einen `String`, eine `Duration` oder eine `Id` nimmt oder gibt, und was ein ganzes Bild nimmt, wie `paper-grain` ([[MATH-49]]).

![[LIB-59]]
