---
type: rule
id: NUM-15
title: "Teilen durch null"
status: proposed
decisions:
  - "[[ADR-0021]]"
implementation: "divide und remainder in 20-expressions geben bei einem Teiler null 0 zurück"
---
# NUM-15 Teilen durch null

> Ist bei `/` oder `mod` mit zwei `Int` der Teiler null, ist das Ergebnis 0.

Die Rechnung scheitert nicht; dazu kommt eine Warnung zur Laufzeit ([[NUM-16]]). Für die Engine heißt das: WGSL ergibt bei `i32` für `e1 / 0` die geteilte Zahl, und ein Teiler, der schon beim Erzeugen des Shaders als null feststeht, macht dieses Erzeugen zum Fehler. Die 0 und dieser Fall sind also Sache der Engine, nicht von WGSL.

```fuga clean value=0
(/ 7 0)
```

```fuga clean value=0
(mod 7 0)
```

```fuga clean value=0
(/ -2147483648 0)
```

Ein Teiler, der auf null fällt, hält das Programm nicht an. Hier zählt `n` von 2 abwärts:

```fuga clean value=6,12,0,-12
(let [n (- (prev n 3) 1)]
  (/ 12 n))
```

Mit zwei `Float` gilt die Regel nicht: `(/ 1.0 0.0)` ergibt Unendlich ([[NUM-11]]), und das kennt das Modell noch nicht (Kasten `non-finite`).
