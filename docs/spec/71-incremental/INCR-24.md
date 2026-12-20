---
type: rule
id: INCR-24
title: "Nativer Zustand läuft in jedem Tick"
status: decided
decisions:
  - "[[ADR-0085]]"
source: "kern 7 Nr. 17"
implementation: "keiner: Einen nativen Operator kennt das Modell nicht und hält an ihm an (Kasten `library`); seinen Zustand nennt der Kasten `native-state` in [[42-reset-when]]"
---
# INCR-24 Nativer Zustand läuft in jedem Tick

> Nativer Zustand läuft in jedem Tick seines Kontexts.

Der zweite Satz von kern 7 Nr. 17 nach der Überschrift, wörtlich ([[ADR-0085]]). Nativer Zustand, etwa `delay`, läuft in jedem Tick seines Kontexts, auch wenn sich seine Eingänge nicht ändern. Das Modell hält an einem Operator der Bibliothek an:

```fuga clean open=library
(delay 1.0 3)
```
