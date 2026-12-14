---
type: rule
id: RASTER-60
title: "Auch ohne Swap"
status: decided
source: "E17 Regel 10"
decisions:
  - "[[ADR-0058]]"
implementation: "resized in [[RASTER-58]]; einen Swap und eine Bezugsgröße, die sich im Lauf ändert, kennt das Modell nicht."
---
# RASTER-60 Auch ohne Swap

> Gilt auch ohne Swap bei geänderter Bezugsgröße (Ergänzung zu E9).

Der Satz aus E17 Regel 10, wörtlich ([[ADR-0058]], Z1.34). Im Dokument wird die Bezugsgröße 4 × 1, ohne Swap. Im Modell hat ein Lauf eine Bezugsgröße; umgerechnet wird wie unter [[RASTER-58]], und ob sich die Größe eines Rasters in einer Zelle ändert, wenn eine Größe im Text eine andere wird, ist offen ([[NR-84]]):

```pycon
>>> print(resized(Raster((2, 1), (0.0, 1.0)), (4, 1)))
4x1[0.0;0.25;0.75;1.0]
```

```fuga clean open=NR-84 ticks=2 size=4x1
(let [ganz 1.0
      k (prev ganz 0.5)
      s (+ (prev s (generate (rel k) (fn [p] (- (* 2.0 p.uv.x) 0.5)))) (generate (rel k) (fn [p] 0.0)))]
  s)
```
