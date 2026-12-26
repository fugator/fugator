---
type: rule
id: FINITE-17
title: "Was die Zelle noch nicht hält, zeigt der Name, wie es ist"
status: decided
decisions:
  - "[[ADR-0162]]"
implementation: "`kept_guarded` in [[FINITE-16]]: `filled_from` nimmt den Teil, den die Zelle nicht hält, aus dem neuen Wert"
---
# FINITE-17 Was die Zelle noch nicht hält, zeigt der Name, wie es ist

> Hält die Zelle für den Wert oder einen Teil davon danach nichts, gibt der Name dort den neuen Wert, wie er ist.

Satz N2 zu W1 ([[ADR-0162]]). Einen alten Wert, den man zeigen könnte, gibt es noch nicht:

```fuga clean value=NaN,NaN,5.0,5.0
(let [t (+ (prev t 0) 1)
      x (if (= t 3) 5.0 (/ 0.0 0.0))
      d (prev x 1.0)]
  x)
```

Ebenso ein Teil; der andere ist gut:

```fuga clean value=[1.0|inf],[2.0|inf],[3.0|6.0],[4.0|6.0]
(let [t (+ (prev t 0) 1)
      xs [(float t) (if (= t 3) 6.0 (/ 1.0 0.0))]
      d (prev xs [0.0 0.0])]
  xs)
```
