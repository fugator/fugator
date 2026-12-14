---
type: rule
id: GPU-07
title: "Oberste Ebene heißt außerhalb eines GPU-Körpers"
status: decided
decisions:
  - "[[ADR-0058]]"
implementation: "on_top in [[66-gpu]]."
---
# GPU-07 Oberste Ebene heißt außerhalb eines GPU-Körpers

> Wo eine Regel über Raster und GPU „oberste Ebene“ sagt, ist jede Stelle außerhalb eines GPU-Körpers gemeint.

Satz N6 zu F4, Karte 4 „A: Alles außerhalb eines GPU-Körpers“ ([[ADR-0058]]). ADR-0024, TICK-01 und die übrigen Stellen, an denen das Wort steht, behalten ihren Sinn. `pegel`, ein `readback` im Körper eines `defop`, ist erlaubt; der Körper eines `defop` ist kein GPU-Körper, solange kein GPU-Körper ihn aufruft:

```fuga clean value=0.0,1.0 size=2x1
(defop pegel [] -> Float (readback (mean (generate (rel 1.0) (fn [p] 1.0)) :else 0.0) 0.0))
(pegel)
```

Ein `defop` in einem `let` bleibt `E-FORM-04` ([[DEFOP-06]]):

```fuga finding=E-FORM-04@1
(let [x (defop pegel [] -> Float 1.0)]
  1.0)
```

Im Delegate von `generate` ist `readback` `E-GPU-13` ([[GPU-49]]).
