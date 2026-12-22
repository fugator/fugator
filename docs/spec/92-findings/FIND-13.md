---
type: rule
id: FIND-13
title: "Eine Stelle, die nichts erwartet"
status: decided
decisions:
  - "[[ADR-0109]]"
implementation: "`each_alone`, `miscalled` und `settle` in [[54-types]]"
---
# FIND-13 Eine Stelle, die nichts erwartet

> Steht ein Ausdruck in einer falsch geschriebenen Form oder ist er ein Argument eines Aufrufs, der `E-AUFRUF-01` bekommt, ist es kein Fehler, dass nichts seinen Typ festlegt.

Satz S5f aus dem Nachtrag des Pakets ([[ADR-0109]]). Das leere `(list)` bekommt seinen Typ von der Stelle, an der es steht, und welche das ist, zeigt erst die Reparatur. `E-TYP-01` ([[TYPE-13]]) kommt darum nicht dazu:

```fuga finding=E-FORM-02@1
(if (list) 2)
```

```fuga finding=E-AUFRUF-01@1
(count [1 2] (list))
```

Ein Fehler, den ein Ausdruck schon hat, bleibt einer:

```fuga finding=E-AUFRUF-01@1,E-TYP-09@1
(count [1 2] (+ 1 true))
```

Ist der Aufruf richtig, ist das leere `(list)` ein Fehler:

```fuga finding=E-TYP-01@1
(count (list))
```
