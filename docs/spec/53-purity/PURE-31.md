---
type: rule
id: PURE-31
title: "Gezählt wird jeder Aufruf im Kreis"
status: proposed
decisions:
  - "[[ADR-0042]]"
implementation: "noch keine: Das Modell hält an jeder Rekursion an (Kasten `recursion` in [[52-defop]]) und wo ein `defop` einen anderen aufruft ([[NR-34]])"
---
# PURE-31 Gezählt wird jeder Aufruf im Kreis

> Gezählt wird jeder Aufruf eines Operators, der in einem Kreis liegt, auch bei zwei Operatoren, die einander aufrufen.

Der dritte Satz der Empfehlung zu P3 ([[ADR-0042]]). Was ein Kreis ist, sagt [[PURE-25]]. Ein Aufruf eines Operators, der in keinem Kreis liegt, zählt danach nicht zur Tiefe; so liest es [[ADR-0042]] unter „Nicht genannt“.

`(gerade 4)` ruft `gerade` und `ungerade` abwechselnd auf, fünf Aufrufe tief, und ergibt true. Das Modell hält an, weil `gerade` den Namen `ungerade` vor dessen Definition benutzt:

```fuga clean open=NR-34
(defop gerade [(n Int)] -> Bool (if (< n 1) true (ungerade (- n 1))))
(defop ungerade [(n Int)] -> Bool (if (< n 1) false (gerade (- n 1))))
(gerade 4)
```
