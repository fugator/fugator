---
type: rule
id: EACH-29
title: "Der Rang zählt überall, wo ein Satz den Element-Schlüssel nennt"
status: decided
decisions:
  - "[[ADR-0052]]"
implementation: "`new-id` gehört zur Bibliothek (Kasten `library` in [[20-expressions]]); beim Swap gibt `frame` ([[69-swap]]) jedem Element die Zellen des Elements mit demselben Schlüssel und Rang"
---
# EACH-29 Der Rang zählt überall, wo ein Satz den Element-Schlüssel nennt

> Der Rang zählt überall, wo ein Satz den Element-Schlüssel nennt: `new-id` gibt zwei Gleichen verschiedene Ids, und beim Swap bekommt das zweite Element mit einem Schlüssel, was das zweite vorher hatte.

Antwort A auf die Karte zu N3 ([[ADR-0052]]): „Rang zählt überall“. E8 bildet `(new-id salz…)` „aus Session, logischer Island, Aufrufstelle samt Element-Schlüssel, Tick und Salz“; der Rang gehört nun zum Element-Schlüssel, und zwei Elemente mit demselben Schlüssel bekommen im selben Tick verschiedene Ids. Das ändert, was E8 gibt. `new-id` kennt das Modell nicht:

```fuga clean open=library
(for-each [x [1 2 2] :key x]
  (new-id x))
```

Beim Swap bekommt jedes Element den Zustand, den das Element mit demselben Schlüssel und demselben Rang vorher hatte ([[SWAP-07]]). Hier haben zwei Elemente den Schlüssel 2; jedes zählt nach dem Swap mit seinem Rang weiter:

```fuga clean value=[1|2|2],[2|4|4],[4|8|8],[6|12|12]
(for-each [x [1 2 2] :key x]
  (let [c (+ (prev c 0) x)] c))
;; === swap 2
(for-each [x [1 2 2] :key x]
  (let [c (+ (prev c 0) (* 2 x))] c))
```
