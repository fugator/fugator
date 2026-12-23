---
type: rule
id: SRC-27
title: "Die Kurve eines Stifts"
status: decided
decisions:
  - "[[ADR-0124]]"
implementation: "keiner: Die Kurve rechnet der Host, bevor das Gerät liefert"
---
# SRC-27 Die Kurve eines Stifts

> Mit `:fit (FitCurve :tolerance e)` ist die Kurve eines Stücks `(fit-curve xs :tolerance e)` über seine Punkte `xs`.

Satz N104 zu P18 ([[ADR-0124]]). Was `fit-curve` ergibt, sagt [[DRAW-73]]. Am Stift rechnet es der Host; das Modell liest `:fit` nicht.

```fuga clean value=0
(Pen stift :fit (FitCurve :tolerance 0.01))
(count (port stift pen))
```
