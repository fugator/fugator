---
type: rule
id: DEFOP-41
title: "Die Zeile eines Befunds an einer Kette"
status: proposed
decisions:
  - "[[ADR-0147]]"
implementation: "`piped` in [[DEFOP-31]] gibt jedem Aufruf die Zeile seines Glieds, und `written_out` in [[70-modules]] setzt ihn an die Stelle der Kette"
---
# DEFOP-41 Die Zeile eines Befunds an einer Kette

> Ist falsch, was eine Kette ergibt, steht der Befund in der Zeile ihres letzten Glieds.

Satz 1 von [[ADR-0147]]. Die Kette ist der Aufruf ihres letzten Glieds ([[DEFOP-31]]), und der beginnt an der Klammer des Glieds ([[FIND-07]]); so ist auch bei `let` und `do` der letzte Ausdruck falsch, von dem der Wert kommt ([[TYPE-28]]). Das Beispiel von Johannes' Karte: `sqrt` in Zeile 2 gibt einen `Float`, wo `if` einen `Bool` braucht.

```fuga finding=E-TYP-09@2
(if (|> 4.0
        (sqrt)) 1 2)
```

```fuga finding=E-TYP-08@1,E-TYP-08@4
1
(|> 1
    (+ 1)
    (* 2))
3
```

Passt nicht das Ganze, sondern der Wert vorn oder ein Glied zum nächsten, steht der Befund dort, wo dieser Wert oder dieses Glied steht:

```fuga finding=E-TYP-09@1
(|> true
    (+ 1)
    (* 2))
```

```fuga finding=E-TYP-09@2
(|> 1
    (= 1)
    (* 2))
```

Ist die Kette selbst anders geschrieben, als der Satz es zeigt, steht der Befund an ihrem Anfang ([[DEFOP-32]]):

```fuga finding=E-FORM-03@1
(|> true
    (if 1 2))
```
