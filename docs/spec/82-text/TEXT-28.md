---
type: rule
id: TEXT-28
title: "Eine Zahl, die nicht hineinpasst"
status: decided
decisions:
  - "[[ADR-0112]]"
implementation: "`eval_parse_int` in [[TEXT-26]] und `float_written` in [[TEXT-27]]"
---
# TEXT-28 Eine Zahl, die nicht hineinpasst

> Liegt die Zahl außerhalb des Bereichs von `Int` oder von `Float`, geben `parse-int` und `parse-float` `(None)`.

Satz N75 zu P17 und W7, Antwort A auf Karte 7 ([[ADR-0112]]): nicht die nächste Grenze, und kein Unendlich von außen.

```fuga clean value=true
(is-none (parse-int "2147483648"))
```

```fuga clean value=2147483647
(or-else (parse-int "2147483647") 0)
```

```fuga clean value=-2147483648
(or-else (parse-int "-2147483648") 0)
```

```fuga clean value=true
(is-none (parse-float "400000000000000000000000000000000000000"))
```

```fuga clean value=true
(is-none (parse-float "-400000000000000000000000000000000000000.0"))
```

Außerhalb des Bereichs von `Float` liegt eine Zahl, die [[NUM-10]] zu Unendlich rundet, wie bei einem Literal. Die größte `Float`, als Text geschrieben und wieder gelesen, ist deshalb eine Zahl ([[TEXT-09]]), obwohl ihr kürzester Text ein wenig über ihr liegt:

```fuga clean value=true
(= (parse-float (str 340282350000000000000000000000000000000.0)) (Some 340282350000000000000000000000000000000.0))
```

```fuga clean value=false
(is-none (parse-float "340282356779733661637539395458142568447.0"))
```

```fuga clean value=true
(is-none (parse-float "340282356779733661637539395458142568448.0"))
```
