---
type: rule
id: EFFECT-02
title: "emit"
status: proposed
decisions:
  - "[[ADR-0041]]"
implementation: "noch keine: Das Modell kennt keine Wirkung und hält an ihr an wie an jedem Operator, den es nicht kennt (Kasten `library` in [[20-expressions]])"
---
# EFFECT-02 `emit`

> `(emit m)` ist `(send m -> system)`.

Bestätigt als Z8 ([[ADR-0041]]). So steht es in NE Abschnitt 9 Punkt 6 (`brainstorming/ne-abschluss.md`, entschieden am 03.12.2026), und ND nimmt es im Nachtrag vom 03.12.2026 auf (`brainstorming/nd-abschluss.md`): "`(emit m)` ist `(send m -> system)`: eine Wirkung nach außen, ein Ereignis und kein Zustand".

Beide Programme tun dasselbe: Sie senden in jedem Tick eine Warnung an `system`. Das Modell hält heute an `emit` und an `send` an:

```fuga clean open=library
(emit (Warn "x"))
```

```fuga clean open=library
(send (Warn "x") -> system)
```
