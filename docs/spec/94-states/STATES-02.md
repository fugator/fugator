---
type: rule
id: STATES-02
title: "Gruppen und Zeilen"
status: decided
decisions:
  - "[[ADR-0145]]"
diagnostic: E-FORM-03
implementation: "`line_parts` und `miswritten` in [[94-states]]"
---
# STATES-02 Gruppen und Zeilen

> Eine Gruppe ist ein Muster und dahinter mindestens eine Zeile, `(to ziel …)` oder `(back-to muster …)`; `to` und `back-to` haben ihre Bedeutung nur dort.

S2 des Pakets ([[ADR-0145]], R1). Eine Gruppe ohne Zeile, ein Zustand ohne Gruppe darum und eine Zeile mit einem anderen Kopf:

```fuga finding=E-FORM-03@3
(defenum Z (A) (B))
(states (A)
  ((A)))
```

```fuga finding=E-FORM-03@3,E-FORM-03@4,E-FORM-03@5,E-FORM-03@6
(defenum Z (A) (B))
(states (A)
  (A)
  7
  [(A) (to (B) :when true)]
  ((A) (go (B) :when true) (to (B) :when true)))
```

Außerhalb ist `to` ein Name wie jeder andere: Bindet ihn niemand, gibt es ihn nicht ([[LET-08]]), und ein Programm darf ihn selbst vergeben. In einem `states` heißt `(to …)` auch dann der Pfeil:

```fuga clean open=library
(defenum Z (A) (B))
(to (A))
```

```fuga clean value=1,2,2
(defenum Z (A) (B))
(defop to [(z Z)] -> Int (match z ((A) 1) ((B) 2)))
(to (states (A) ((A) (to (B) :when true))))
```
