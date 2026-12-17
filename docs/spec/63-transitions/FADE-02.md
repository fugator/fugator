---
type: rule
id: FADE-02
title: "Still blendet nichts"
status: decided
source: "kern 8 Nr. 1 (W9 Regel 1)"
decisions:
  - "[[ADR-0070]]"
implementation: "folgt aus den Regeln dieses Kapitels: Das Modell blendet nur, wo ein Programm `xfade` schreibt; den Ton beim Swap kennt es nicht (ND)"
---
# FADE-02 Still blendet nichts

> Still blendet nichts, außer dem Ton über einen Block.

Der zweite Satz von kern 8 Nr. 1, wörtlich ([[ADR-0070]], Z1.2). Ein Wert, der sich ändert, springt, auch der Wert eines Namens:

```fuga clean value=0.5,0.5,0.75,0.75
(let [t (+ (prev t 0) 1)
      x (if (< t 3) 0.5 0.75)]
  x)
```

Der Ton, der bei einem Swap über einen Block blendet, gehört zum Swap (W9 Regel 4, ND); das Modell hat keinen Swap.
