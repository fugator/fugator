---
type: rule
id: EACH-33
title: "merge führt Events jeder Herkunft zusammen"
status: decided
decisions:
  - "[[ADR-0052]]"
implementation: "noch keine: `merge` gehört zur Bibliothek, und Events kommen aus Ports (Kasten `library` in [[20-expressions]], Kasten `ports` in [[60-islands]])"
---
# EACH-33 `merge` führt Events jeder Herkunft zusammen

> `merge` führt Events jeder Herkunft in der Tick-Ordnung zusammen; stehen zwei an derselben Position, kommt zuerst das aus dem früheren Argument.

Satz N2 zu F1, Antwort A ([[ADR-0052]]): „Events jeder Herkunft“. Weil ein `for-each` über Events wieder Events liefert ([[EACH-03]]), kann `merge` sie mit anderen zusammenführen. Kommen in einem Tick zwei Events `e1` und `e2`, ergibt das Beispiel Events `1`, `2`, `1`, `2`: zuerst die beiden an der Position von `e1`, das aus dem früheren Argument vorn. Das Modell hält am Port an:

```fuga clean open=library
(let [pen (port stift pen)]
  (merge (for-each [e pen] 1) (for-each [e pen] 2)))
```
