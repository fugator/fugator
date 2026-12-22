---
type: rule
id: GPU-77
title: "Subnormale Zahlen an einem Vergleich"
status: proposed
decisions:
  - "[[ADR-0129]]"
implementation: "Das Modell rechnet auf jedem Ort die Bedeutung ([[GPU-16]]); was eine GPU davon abweichen darf, misst die Engine an ihrer eigenen Referenz auf der CPU."
---
# GPU-77 Subnormale Zahlen an einem Vergleich

> Dabei darf jeder Schritt, auch der Vergleich selbst, eine subnormale Zahl als 0 nehmen, auch wenn sie genau ist.

Satz N24 ([[ADR-0129]]), ohne Karte, zu [[NR-100]]. WGSL erlaubt es, und [[AN-03]] nennt es in seiner Notiz; gemessen kippte an einer GPU aus Software nur dadurch ein Vergleich, 6 von 1 048 576. Eine subnormale Zahl liegt unter 2⁻¹²⁶, das sind rund 0,00000000000000000000000000000000000001. 10⁻⁴⁰ ist größer als 0, und das Modell gibt 1; eine GPU darf hier 0 oder 1 geben:

```fuga clean value=gpu[1]
(let [ps (pool Float :capacity 1 :init (fn [i] 0.0000000000000000000000000000000000000001))]
  (count (filter ps (fn [x] (< 0.0 x)))))
```

10⁻³⁰ ist nicht subnormal. Hier gibt jede GPU 1:

```fuga clean value=gpu[1]
(let [ps (pool Float :capacity 1 :init (fn [i] 0.000000000000000000000000000001))]
  (count (filter ps (fn [x] (< 0.0 x)))))
```
