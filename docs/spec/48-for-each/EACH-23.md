---
type: rule
id: EACH-23
title: "Ein Typ der Bibliothek als Schlüssel"
status: decided
decisions:
  - "[[ADR-0052]]"
implementation: "noch keine: Typen der Bibliothek kennt das Modell nicht (Kasten `library` in [[20-expressions]])"
---
# EACH-23 Ein Typ der Bibliothek als Schlüssel

> Ein Typ der Bibliothek als Schlüssel, wie `StrokeId` in `15-strich-leben` oder die Id eines `Body` in `03-foyer`, muss einer dieser Typen sein; welcher, legt die Bibliothek fest.

Der dritte Satz von Z3 ([[ADR-0052]]). Die Typen der Bibliothek und ihre Operatoren kennt das Modell nicht:

```fuga clean open=library
(for-each [x [5 6] :key (stroke-id x)]
  (let [n (+ (prev n 0) x)] n))
```
