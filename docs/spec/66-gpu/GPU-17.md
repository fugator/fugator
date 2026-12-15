---
type: rule
id: GPU-17
title: "Was keine Regel verbietet, darf im GPU-Körper stehen"
status: decided
decisions:
  - "[[ADR-0058]]"
implementation: "Nur die Regeln dieses Kapitels melden etwas in einem GPU-Körper."
---
# GPU-17 Was keine Regel verbietet, darf im GPU-Körper stehen

> Was keine Regel in einem GPU-Körper verbietet, darf dort stehen.

Satz N3 zu F2, Karte 2 „A: Alles, was nicht verboten ist“ ([[ADR-0058]]). Eine neue Form sagt in ihrem Paket, ob sie auf der GPU geht. Ein `let` und ein `if` im Delegate sind erlaubt:

```fuga clean value=2x1[0.5;1.0] size=2x1
(generate (rel 1.0) (fn [p] (let [x (* p.uv.x 2.0)] (if (< x 1.0) x 1.0))))
```

Im Dokument ergibt ein Enum mit Payload unter F2 `[0.25 0.0]`; ein Raster aus Fällen eines Enums kennt das Modell nicht (Kasten `raster-signatures` in [[67-rasters]]).
