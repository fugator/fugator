---
type: rule
id: LAG-20
title: "Wenn der Rechner schläft"
status: decided
decisions:
  - "[[ADR-0181]]"
implementation: "keiner: Welche Uhr die Show-Zeit zählt, wählt der Host"
---
# LAG-20 Wenn der Rechner schläft

> Schläft der Rechner, steht die Show-Zeit.

Satz Z7 ([[ADR-0181]]). Wer den Laptop in der Probe zuklappt und nach dem Essen wieder öffnet, findet die Show dort, wo sie war, wie nach einem Neustart mit `:resume` (E6: „Die Show-Zeit läuft weiter, wo sie stand.“). Anders als bei einem Hänger läuft dabei auch keine Musik weiter, und niemand erwartet, dass die Show ohne den Rechner weitergegangen ist.
