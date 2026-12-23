---
type: rule
id: GPU-82
title: "Ein Wert auf der GPU, wo einer der CPU erwartet wird"
status: decided
diagnostic: E-TYP-09
decisions:
  - "[[ADR-0111]]"
implementation: "`joined` in [[54-types]] merkt sich die Stelle (`sides`), und `two_types` in [[GPU-79]] meldet sie, wo sie auf oberster Ebene läuft."
---
# GPU-82 Ein Wert auf der GPU, wo einer der CPU erwartet wird

> Steht auf oberster Ebene ein `(GpuValue T)`, wo ein `T` erwartet wird, ist es `E-TYP-09`, außer der Operator wird geliftet oder eine andere Regel nennt den Code.

Satz N14 zu Punkt W2 ([[ADR-0111]], ohne Karte), denn „den Ort eines Werts bestimmt sein Typ“ ([[GPU-01]]), und zurück auf die CPU geht es nur über `readback`. `m` ist hier ein Wert auf der GPU:

```fuga finding=E-TYP-09@3 size=2x1
(defrecord P (hell Float))
(let [m (mean (generate (rel 1.0) (fn [p] p.uv.x)) :else 0.0)]
  (P :hell m))
```

```fuga clean value=0.0,0.5 size=2x1 ticks=2
(defrecord P (hell Float))
(let [m (mean (generate (rel 1.0) (fn [p] p.uv.x)) :else 0.0)
      p (P :hell (readback m 0.0))]
  p.hell)
```

Ein Operator, der ein Bild nimmt, wird nicht geliftet ([[RASTER-31]]); sein anderer Parameter nimmt den Ort, der dasteht:

```fuga finding=E-TYP-09@4 size=2x1
(defop dunkler [(b (Texture Float)) (k Float)] -> (Texture Float) (* b k))
(let [a (generate (rel 1.0) (fn [p] p.uv.x))
      m (mean a :else 0.0)]
  (dunkler a m))
```

```fuga clean value=2x1[0.125;0.375] size=2x1
(defop dunkler [(b (Texture Float)) (k (GpuValue Float))] -> (Texture Float) (* b k))
(let [a (generate (rel 1.0) (fn [p] p.uv.x))
      m (mean a :else 0.0)]
  (dunkler a m))
```

Ebenso, wo erst der Aufruf eines `fn` zeigt, was auf der GPU liegt; der Fehler steht im Körper, an der Stelle, die nicht passt:

```fuga finding=E-TYP-09@2 size=2x1
(let [a (generate (rel 1.0) (fn [p] p.uv.x))
      h (fn [b] (if true 1.0 (mean b :else 0.0)))]
  (h a))
```

Geliftet wird `*` ([[RASTER-30]]), und einen anderen Code nennen [[RASTER-28]] und [[GPU-27]] an Größen und Schrittzahlen und [[RASTER-41]] an Bedingungen:

```fuga clean value=gpu[1.0] size=2x1
(* (mean (generate (rel 1.0) (fn [p] p.uv.x)) :else 0.0) 2.0)
```

```fuga finding=E-GPU-02@2 size=2x1
(let [a (generate (rel 1.0) (fn [p] p.uv.x))]
  (iterate 0.0 (count a) (fn [x i] (+ x 1.0))))
```

```fuga finding=E-LIFT-01@2 size=2x1
(let [a (generate (rel 1.0) (fn [p] p.uv.x))]
  (if (< 0.1 (mean a :else 0.0)) 1.0 2.0))
```
