---
type: rule
id: INCR-24
title: "Nativer Zustand läuft in jedem Tick"
status: decided
decisions:
  - "[[ADR-0085]]"
source: "kern 7 Nr. 17"
implementation: "wie jede Zelle: `CELLS` in [[83-state-operators]] für `delay` und in [[89-native]] für `defnative`"
---
# INCR-24 Nativer Zustand läuft in jedem Tick

> Nativer Zustand läuft in jedem Tick seines Kontexts.

Der zweite Satz von kern 7 Nr. 17 nach der Überschrift, wörtlich ([[ADR-0085]]). Nativer Zustand, etwa `delay`, läuft in jedem Tick seines Kontexts, auch wenn sich seine Eingänge nicht ändern. Hier steht `x`, und `delay` läuft trotzdem in jedem Tick (`L` im Bericht, [[INCR-18]]):

```fuga clean value=1.0,1.0,1.0
(delay 1.0 3)
```

```pycon
>>> report('(delay 1.0 3)')
L L L L  (delay 1.0 3)
```

Ein `defnative` mit `:state :opaque` ist ebenso eine Zelle ([[NATIVE-40]]); seinen Code rechnet das Modell nicht (Kasten `native-code` in [[89-native]]).
