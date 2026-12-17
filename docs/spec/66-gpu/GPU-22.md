---
type: rule
id: GPU-22
title: "GPU-fähig je Ausprägung"
status: decided
decisions:
  - "[[ADR-0058]]"
  - "[[ADR-0080]]"
implementation: "gpu_bodies in [[66-gpu]] folgt den Aufrufen in einem GPU-Körper; :gpu hält am Kasten options ([[GPU-21]])."
---
# GPU-22 GPU-fähig je Ausprägung

> Ob eine Ausprägung eines Operators GPU-fähig ist, leitet der Compiler daraus ab, ob ihr Körper in der Teilmenge für WGSL liegt; `:gpu` am `defop` ist die Zusage dafür.

Der Wortlaut steht so in [[ADR-0080]] (Karte 6) und sagt als ganzer Satz, was hier vorher stand: „Zeile „GPU-fähig“ von 9.4: abgeleitet aus „Körper in der Teilmenge für WGSL (W7)“, je Ausprägung, als Zusage am `defop` `:gpu`.“, aus [[ADR-0058]]. Wo die Erläuterung von Quelle oder Wortlaut spricht, meint sie diesen alten Wortlaut.

Die Zeile aus der Tabelle von kern 9.4, als Satz gefasst wie Z1.60 im Dokument, mit ihren Worten in Anführungszeichen ([[ADR-0058]]). `(zaehle 3)` ergibt auf der CPU 3.0; im Delegate von `generate` aufgerufen ist dieselbe Ausprägung `E-SCHLEIFE-02` am Aufruf ([[GPU-25]]):

```fuga clean value=3.0
(defop zaehle [(n Int)] -> Float (fold 0.0 (range n) (fn [s i] (+ s 1.0))))
(zaehle 3)
```

```fuga finding=E-SCHLEIFE-02@2 size=2x1
(defop zaehle [(n Int)] -> Float (fold 0.0 (range n) (fn [s i] (+ s 1.0))))
(generate (rel 1.0) (fn [p] (zaehle 3)))
```

Mit `:gpu` stünde der Fehler an der Definition; das Modell hält dort an ([[GPU-21]]).
