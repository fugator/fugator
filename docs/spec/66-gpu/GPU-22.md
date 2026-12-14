---
type: rule
id: GPU-22
title: "GPU-fähig je Ausprägung"
status: decided
source: "kern 9.4"
decisions:
  - "[[ADR-0058]]"
implementation: "gpu_bodies in [[66-gpu]] folgt den Aufrufen in einem GPU-Körper; :gpu hält am Kasten options ([[GPU-21]])."
---
# GPU-22 GPU-fähig je Ausprägung

> Zeile „GPU-fähig“ von 9.4: abgeleitet aus „Körper in der Teilmenge für WGSL (W7)“, je Ausprägung, als Zusage am `defop` `:gpu`.

Der Satz aus kern 9.4, wörtlich ([[ADR-0058]], Z1.60). `(zaehle 3)` ergibt auf der CPU 3.0; im Delegate von `generate` aufgerufen ist dieselbe Ausprägung `E-SCHLEIFE-02` am Aufruf ([[GPU-25]]):

```fuga clean value=3.0
(defop zaehle [(n Int)] -> Float (fold 0.0 (range n) (fn [s i] (+ s 1.0))))
(zaehle 3)
```

```fuga finding=E-SCHLEIFE-02@2 size=2x1
(defop zaehle [(n Int)] -> Float (fold 0.0 (range n) (fn [s i] (+ s 1.0))))
(generate (rel 1.0) (fn [p] (zaehle 3)))
```

Mit `:gpu` stünde der Fehler an der Definition; das Modell hält dort an ([[GPU-21]]).
