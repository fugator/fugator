---
type: rule
id: READ-04
title: "Jede Klammer schließt ihre eigene Art"
status: proposed
decisions:
  - "[[ADR-0030]]"
diagnostic: E-READ-01
implementation: "die Prüfung steht in `read` ([[READ-01]]), die Meldung entsteht in `check_text` (Kapitel 90)"
---
# READ-04 Jede Klammer schließt ihre eigene Art

> Jede Klammer wird von ihrer eigenen Art geschlossen.

Die Meldung `E-READ-01` ist neu; im Fehlerkorpus steht sie noch nicht.

```fuga finding=E-READ-01@1
(let [a 1) a]
```

```fuga finding=E-READ-01@2
(+ 1 2)
(+ 1 2
```

```fuga finding=E-READ-01@1
(+ 1 2))
```

```fuga clean value=6
(+ (+ 1 2) 3)
```
