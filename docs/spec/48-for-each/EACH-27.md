---
type: rule
id: EACH-27
title: "Bei doppelten Schlüsseln bekommt das erste Element den Zustand"
status: decided
source: "kern 4.5 Nr. 3 (E3)"
decisions:
  - "[[ADR-0052]]"
implementation: "folgt aus `ranked` in [[EACH-28]]: Das erste Element mit einem Schlüssel hat den Rang 0 und damit den Zustand des Schlüssels; die Warnung zur Laufzeit zeigt das Modell nicht (Kasten `warnings` in [[20-expressions]])"
---
# EACH-27 Bei doppelten Schlüsseln bekommt das erste Element den Zustand

> Bei doppelten Schlüsseln bekommt das erste Element den Zustand, dazu ein Fehlerstatus (Nachtrag vom 02.12.2026, NE: eine Warnung zur Laufzeit; das Programm rechnet weiter).

Der zweite Satz von kern 4.5 Nr. 3, wörtlich ([[ADR-0052]], Z15). In Tick 2 stehen zwei Elemente mit dem Schlüssel 5; das erste, jetzt an zweiter Stelle, rechnet mit dem Zustand weiter, den der Schlüssel 5 hatte:

```fuga clean value=[1],[1|2|1],[2|3|2]
(let [t (+ (prev t -1) 1)]
  (for-each [x (if (< t 1) [5] [6 5 5]) :key x]
    (let [n (+ (prev n 0) 1)] n)))
```

Was das zweite bekommt, sagt [[EACH-28]]: einen eigenen Zustand nach seinem Rang.
