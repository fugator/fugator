---
type: rule
id: GPU-76
title: "Was readback nimmt und gibt"
status: decided
decisions:
  - "[[ADR-0111]]"
implementation: "`type_readback` in [[66-gpu]]."
---
# GPU-76 Was readback nimmt und gibt

> Aus einem `(GpuValue T)` und einem Startwert vom Typ `T` gibt `readback` ein `T`.

Satz N21 zu Punkt P2 ([[ADR-0111]], ohne Karte). Im ersten Tick ist es der Startwert, danach der Wert von der GPU ([[GPU-50]]), und das Ergebnis ist ein Wert der CPU:

```fuga clean value=1.0,1.5 size=2x1 ticks=2
(let [a (generate (rel 1.0) (fn [p] p.uv.x))]
  (if (< (readback (mean a :else 0.0) 0.0) 0.1) 1.0 1.5))
```

```fuga clean value=0,2 size=2x1 ticks=2
(readback (count (generate (rel 1.0) (fn [p] p.uv.x))) 0)
```

Ein Startwert mit einem anderen Typ und ein Wert, der schon auf der CPU liegt, sind `E-TYP-09`:

```fuga finding=E-TYP-09@1 size=2x1
(readback (count (generate (rel 1.0) (fn [p] p.uv.x))) false)
```

```fuga finding=E-TYP-09@1
(readback 1.0 0.0)
```

Was `readback` nimmt, hat keine Dimension; ein ganzes Bild kommt so nicht zurück ([[GPU-51]]).
