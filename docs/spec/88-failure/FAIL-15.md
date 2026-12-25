---
type: rule
id: FAIL-15
title: "`raise` mit etwas anderem"
status: decided
diagnostic: E-TYP-09
decisions:
  - "[[ADR-0125]]"
implementation: "`type_raise` in [[FAIL-14]]"
---
# FAIL-15 `raise` mit etwas anderem

> Steht hinter `raise` etwas anderes, ist es `E-TYP-09`.

Satz S6b zu P6 ([[ADR-0125]]); „etwas anderes“ ist, was weder `String` noch `Error` ist ([[FAIL-14]]):

```fuga finding=E-TYP-09@1
(+ 1 (raise 3))
```

```fuga clean value=_
(+ 1 (raise "3"))
```

Auch ein eigener Grund ist kein `Error`. Wer eigene Gründe hat, gibt ein `Result` zurück ([[FAIL-27]]):

```fuga finding=E-TYP-09@2
(defenum Grund (KeinNetz) (KeinSensor))
(+ 1 (raise (KeinNetz)))
```

Ein `raise` nimmt genau ein Argument ([[DEFOP-34]]):

```fuga finding=E-AUFRUF-01@1
(+ 1 (raise))
```

```fuga finding=E-AUFRUF-01@1
(+ 1 (raise "ein" "zwei"))
```

Auch allein und an einer Liste, deren Typ offen ist, ist es nur dieser Fehler:

```fuga finding=E-TYP-09@1
(raise 1)
```

```fuga finding=E-TYP-09@1
(raise [])
```
