---
type: rule
id: DEFOP-41
title: "Die Zeile eines Befunds an einer Kette"
status: proposed
decisions:
  - "[[ADR-0147]]"
implementation: "`piped` in [[DEFOP-31]] gibt jedem Aufruf die Zeile seines Glieds, und `modules_read` in [[70-modules]] setzt ihn an die Stelle der Kette"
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

Ein `(do)` am Ende gibt nur weiter, was vor ihm steht. Der Wert kommt dann vom Glied davor, und dort steht der Befund, wie bei jedem `do` ([[TYPE-28]]):

```fuga finding=E-TYP-09@2
(if (|> 4.0
        (sqrt)
        (do)) 1 2)
```

Ist im Inneren einer Kette etwas falsch, steht der Befund, wo er in den geschriebenen Aufrufen steht ([[FIND-07]]). Hat der Wert vorn oder ein Glied nicht den Typ, den das nächste dort braucht, ist es die Zeile dieses Werts oder dieses Glieds:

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

Fehlt dem Typ dagegen die Instanz, die ein Glied braucht, ist es dessen Aufruf ([[IFACE-22]]):

```fuga finding=E-TYP-12@2
(|> true
    (< false))
```

Ist die Kette selbst anders geschrieben, als der Satz es zeigt, steht der Befund an ihrem Anfang ([[DEFOP-32]]):

```fuga finding=E-FORM-03@1
(|> true
    (if 1 2))
```
