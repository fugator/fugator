---
type: rule
id: STATES-04
title: "Ein Enum"
status: decided
decisions:
  - "[[ADR-0145]]"
diagnostic: E-TYP-09
implementation: "`type_states` in [[94-states]]"
---
# STATES-04 Ein Enum

> `start` und jedes Ziel haben denselben Typ, ein Enum, sonst ist es der Fehler zweier Zweige eines `if`.

Der zweite Teil von S3 des Pakets ([[ADR-0145]], Karte 1). Den Fehler zweier Zweige sagt [[TYPE-04]]:

```fuga finding=E-TYP-09@2
(defenum Z (A) (B))
(states (A) ((A) (to 3 :when true)))
```

```fuga finding=E-TYP-09@1
(states 1 (_ (to 2 :when true)))
```

Ist ein Ziel falsch, ist nur das der Fehler, und nicht auch, wo der Wert gebraucht wird ([[TYPE-25]]):

```fuga finding=E-TYP-09@4
(defenum Z (A) (B))
(+ 1
  (states (A)
    ((A) (to 3 :when true))))
```

Auch ein Enum der Bibliothek ist eines:

```fuga clean value=false,true,true
(is (states (None) ((None) (to (Some 1) :when true))) Some)
```

Das Muster einer Gruppe und das hinter `back-to` haben den Typ der Zustände, das hinter `:on` den der Events; ein Fall eines anderen Typs ist der Fehler von [[MATCH-04]]:

```fuga finding=E-MUSTER-02@4,E-MUSTER-02@5,E-MUSTER-02@6
(defenum Z (A) (B))
(defenum T (Go))
(OscIn pult :port 8000 :out [(op (Events T) :at "/op")])
(states (A) :events (port pult op) ((Go) (to (B) :when true))
  ((A) (to (B) :on (B)))
  ((B) (back-to (Go) :when true) (to (A) :when true)))
```

Hinter `:events` stehen Events, hinter `:after` ein `Float` und hinter `:when` ein `Bool`:

```fuga finding=E-TYP-09@2,E-TYP-09@4,E-TYP-09@5
(defenum Z (A) (B))
(states (A) :events 3
  ((A) (to (B)
         :after (seconds 1.0)
         :when 1)))
```
