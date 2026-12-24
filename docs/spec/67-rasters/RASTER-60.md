---
type: rule
id: RASTER-60
title: "Auch ohne Swap"
status: decided
decisions:
  - "[[ADR-0058]]"
  - "[[ADR-0080]]"
implementation: "`held_anew` in [[RASTER-77]] mit `resized` aus [[RASTER-58]]; eine Bezugsgröße, die sich im Lauf ändert, kennt das Modell nicht. Nach einem Swap rechnet `sized_anew` in [[SWAP-64]] um."
---
# RASTER-60 Auch ohne Swap

> Die Größe eines Rasters wird auch ohne Swap umgerechnet, wenn sich die Bezugsgröße ändert.

Der Wortlaut steht so in [[ADR-0080]] (Karte 6) und sagt als ganzer Satz, was hier vorher stand: „Gilt auch ohne Swap bei geänderter Bezugsgröße (Ergänzung zu E9).“, mit der Quelle E17 Regel 10. Wo die Erläuterung von Quelle oder Wortlaut spricht, meint sie diesen alten Wortlaut.

Der Satz aus E17 Regel 10, wörtlich ([[ADR-0058]], Z1.34). Im Dokument wird die Bezugsgröße 4 × 1, ohne Swap. Im Modell hat ein Lauf eine Bezugsgröße; umgerechnet wird wie unter [[RASTER-58]] und [[RASTER-77]]. Wird eine Größe im Text eine andere, ändert sich die Größe des Rasters in der Zelle nicht ([[RASTER-76]]), und `+` scheitert an zwei Größen ([[RASTER-24]]):

```pycon
>>> print(resized(Raster((2, 1), (0.0, 1.0)), (4, 1)))
4x1[0.0;0.25;0.75;1.0]
```

```fuga clean value=2x1[0.0;1.0],_ size=4x1
(let [ganz 1.0
      k (prev ganz 0.5)
      s (+ (prev s (generate (rel k) (fn [p] (- (* 2.0 p.uv.x) 0.5)))) (generate (rel k) (fn [p] 0.0)))]
  s)
```
