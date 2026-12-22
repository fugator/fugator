---
type: rule
id: PORT-16
title: "Den eigenen Ausgang lesen"
status: decided
decisions:
  - "[[ADR-0056]]"
implementation: "jede Nachricht geht an jede Island, auch an ihren Sender, und [[ISLAND-03]] stellt sie an einen späteren Tick zu; im Sample-Takt mit Blöcken nimmt `arrival` für die eigene Nachricht die Uhr aus [[ISLAND-36]]"
---
# PORT-16 Den eigenen Ausgang lesen

> Eine Island darf ihren eigenen Ausgang lesen; sie liest ihn wie jeder Leser, frühestens einen Tick später.

Aus Z5 ([[ADR-0056]]), eine Lesart: kern 10.3 führt es als offen („Was eine Island liest, wenn sie ihren eigenen Port nennt“), kein Satz nimmt es aus, und mit [[ISLAND-03]] und [[ZS-19]] ist es die einzige Lesung ohne neue Regel.

Das Beispiel des Dokuments: `a` sendet 1, 2, 3; `main` liest es jeweils einen Tick später:

```fuga clean value=0,1,2,3
(defisland a :tick 60 :out [(n Int :init 0)]
  (send (+ (port a n) 1) -> n))
(port a n)
```

Rechnet die Island im Sample-Takt mit Blöcken von mehr als einem Sample ([[ISLAND-22]]), liest sie ihren eigenen Ausgang so, wie sie ihn mit Blöcken von einem Sample läse ([[ISLAND-36]]).
