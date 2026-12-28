---
type: rule
id: LAG-32
title: "Wann `play` es meldet"
status: decided
decisions:
  - "[[ADR-0181]]"
implementation: "keiner: Meldungen von `play` schreibt der Host"
---
# LAG-32 Wann `play` es meldet

> Die Meldung kommt, wenn in drei Sekunden nacheinander Ticks ausfallen, dann höchstens einmal in der Minute, solange es anhält, und einmal, wenn eine Minute lang keiner mehr ausfiel.

Satz M2 ([[ADR-0181]]). Ein einzelner Ruckler oder Hänger gibt keine Meldung, er wird gezählt: „einzelne Ticks oder Bilder kommen nicht rechtzeitig | nichts; gezählt“ (6.6 Punkt 2).
