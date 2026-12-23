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

Satz N104 zu P18 ([[ADR-0124]]). `fit-curve` bringt das Paket „Gemälde und Animation“ (Pull Request 348); an seinem Namen hält das Modell an, an `:fit` nicht, denn der Host liest ihn.

```fuga clean value=0
(Pen stift :fit (FitCurve :tolerance 0.01))
(count (port stift pen))
```
