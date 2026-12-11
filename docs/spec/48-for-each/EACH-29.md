---
type: rule
id: EACH-29
title: "Der Rang zählt überall, wo ein Satz den Element-Schlüssel nennt"
status: decided
decisions:
  - "[[ADR-0052]]"
implementation: "noch keine: `new-id` gehört zur Bibliothek (Kasten `library` in [[20-expressions]]), und einen Swap kennt das Modell nicht (Kasten `swap-entry` in [[46-entered]])"
---
# EACH-29 Der Rang zählt überall, wo ein Satz den Element-Schlüssel nennt

> Der Rang zählt überall, wo ein Satz den Element-Schlüssel nennt: `new-id` gibt zwei Gleichen verschiedene Ids, und beim Swap bekommt das zweite Element mit einem Schlüssel, was das zweite vorher hatte.

Antwort A auf die Karte zu N3 ([[ADR-0052]]): „Rang zählt überall“. E8 bildet `(new-id salz…)` „aus Session, logischer Island, Aufrufstelle samt Element-Schlüssel, Tick und Salz“; der Rang gehört nun zum Element-Schlüssel, und zwei Elemente mit demselben Schlüssel bekommen im selben Tick verschiedene Ids. Das ändert, was E8 gibt. `new-id` kennt das Modell nicht:

```fuga clean open=library
(for-each [x [1 2 2] :key x]
  (new-id x))
```

Beim Swap bekommt jedes Element den Zustand, den das Element mit demselben Schlüssel und demselben Rang vorher hatte. Einen Swap kennt das Modell nicht; ein Lauf hat eine Fassung des Programms.
