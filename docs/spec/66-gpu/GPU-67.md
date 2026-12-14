---
type: rule
id: GPU-67
title: "Eine Warnung aus einem GPU-Körper zählt Texel und Elemente"
status: decided
decisions:
  - "[[ADR-0058]]"
implementation: "Warnungen zeigt das Modell nicht (Kasten warnings in [[20-expressions]]); es rechnet jeden Texel wie auf der CPU ([[NUM-16]])."
---
# GPU-67 Eine Warnung aus einem GPU-Körper zählt Texel und Elemente

> Eine Warnung aus einem GPU-Körper gehört zur Meldung ihres Ausdrucks; die Texel und Elemente, an denen sie entsteht, stehen darin gezählt und machen keine eigene.

Satz N32 zu P12 ([[ADR-0058]]). Das Beispiel zu P12: bei 4 × 1 teilt `Int` zur Null hin ([[ADR-0020]]), durch null ergibt 0 ([[ADR-0021]]), und eine Meldung der Stufe Warnung an diesem Ausdruck sagt „Teilen durch null in 1 von 4 Texeln“:

```fuga clean value=4x1[-7;0;7;3] size=4x1
(generate (rel 1.0) (fn [p] (/ 7 (- p.px.x 1))))
```
