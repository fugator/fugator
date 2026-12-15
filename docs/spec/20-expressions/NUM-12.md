---
type: rule
id: NUM-12
title: "Int-Literal außerhalb des Bereichs"
status: proposed
decisions:
  - "[[ADR-0017]]"
implementation: "`settle` in [[54-types]]"
---
# NUM-12 `Int`-Literal außerhalb des Bereichs

> Ein Zahlliteral vom Typ `Int` außerhalb von −2147483648 bis 2147483647 ist ein Fehler.

Das kleinste `Int` lässt sich als Literal schreiben:

```fuga clean value=-2147483648
-2147483648
```

Bei einem Literal ohne Punkt hängt es an [[NUM-08]]: Wo ein `Float` erwartet wird, ist `2147483648` die Zahl 2147483648.0:

```fuga clean value=2147483648.0
(+ 2147483648 0.0)
```

Sonst ist es ein `Int` und nach dem Satz ein Fehler. Welchen Code er bekommt, sagt kein Text; das fragt [[NR-92]], und bis dahin hält das Modell an, auch in einem Zweig, der nie läuft:

```fuga clean open=NR-92
2147483648
```

```fuga clean open=NR-92
-2147483649
```

```fuga clean open=NR-92
(if false 2147483648 0)
```

## Modell

Welchen Typ das Literal hat, weiß erst der Prüfer der Typen ([[54-types]], `settle`); dort hält das Modell an einem `Int` außerhalb des Bereichs an.
