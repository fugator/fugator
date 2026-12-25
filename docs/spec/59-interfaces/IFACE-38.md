---
type: rule
id: IFACE-38
title: "Keine Instanz für einen Wert auf der GPU"
status: proposed
diagnostic: E-TYP-16
decisions:
  - "[[ADR-0150]]"
implementation: "`declare_instances` in [[59-interfaces]]"
---
# IFACE-38 Keine Instanz für einen Wert auf der GPU

> Eine Instanz für `(GpuValue T)` ist `E-TYP-16`.

Satz K3 ([[ADR-0150]]), die Antwort auf [[NR-153]]. Für einen Wert auf der GPU gilt die Instanz für `T`, im GPU-Körper, weil es dort derselbe Typ ist ([[GPU-79]]), und auf oberster Ebene geliftet ([[IFACE-36]]). Wo ein Wert liegt, ändert so nicht, was eine Methode mit ihm rechnet:

```fuga finding=E-TYP-16@2 size=2x1
(definterface Hell [t] (hell [(x t)] -> Float))
(instance Hell (GpuValue Float) (hell [x] (* 10.0 x)))
(generate (rel 1.0) (fn [p] (hell p.uv.x)))
```

```fuga clean value=2x1[50.0;150.0] size=2x1
(definterface Hell [t] (hell [(x t)] -> Float))
(instance Hell Float (hell [x] (* 100.0 x)))
(let [a (generate (rel 1.0) (fn [p] p.uv.x))]
  (generate (rel 1.0) (fn [p] (+ (hell (texel a p.px)) (hell p.uv.x)))))
```

Eine für `(Texture T)` darf es geben, denn ein ganzes Bild ist etwas anderes als sein Texel ([[IFACE-36]]):

```fuga clean value=2.0 size=2x1
(definterface Hell [t] (hell [(x t)] -> Float))
(instance Hell (Texture Float) (hell [x] 2.0))
(let [a (generate (rel 1.0) (fn [p] p.uv.x))]
  (hell a))
```
