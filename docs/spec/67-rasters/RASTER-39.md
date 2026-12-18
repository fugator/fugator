---
type: rule
id: RASTER-39
title: "Auf oberster Ebene ein Wert der CPU"
status: decided
decisions:
  - "[[ADR-0058]]"
  - "[[ADR-0080]]"
implementation: "lifted_condition in [[GPU-30]] und [[RASTER-41]]; readback in [[GPU-49]]."
---
# RASTER-39 Auf oberster Ebene ein Wert der CPU

> Auf oberster Ebene ist die Bedingung einer Form ein Wert auf der CPU; ein Wert der GPU kommt nur über `readback` dorthin.

Der Wortlaut steht so in [[ADR-0080]] (Karte 6) und sagt als ganzer Satz, was hier vorher stand: „Oberste Ebene: CPU-Wert (GPU-Wert nur über `readback`).“, mit der Quelle E8. Wo die Erläuterung von Quelle oder Wortlaut spricht, meint sie diesen alten Wortlaut.

Der Satz aus E8, wörtlich ([[ADR-0058]], Z1.54). Ein Wert auf der GPU als Bedingung auf oberster Ebene ist `E-LIFT-01`:

```fuga finding=E-LIFT-01@2 size=2x2
(let [a (generate (rel 1.0) (fn [p] (+ (* 2.0 p.uv.x) (- (* 4.0 p.uv.y) 0.5))))]
  (if (< 0.5 (mean a :else 0.0)) 1 2))
```

Über `readback` geht es, einen Tick später ([[GPU-55]]):

```fuga clean value=2,1 size=2x2
(let [a (generate (rel 1.0) (fn [p] (+ (* 2.0 p.uv.x) (- (* 4.0 p.uv.y) 0.5))))]
  (if (< 0.5 (readback (mean a :else 0.0) 0.0)) 1 2))
```
