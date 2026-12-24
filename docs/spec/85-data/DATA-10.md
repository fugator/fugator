---
type: rule
id: DATA-10
title: "Ein Schlüssel ohne Wert"
status: decided
decisions:
  - "[[ADR-0112]]"
diagnostic: E-FORM-03
implementation: "`scan_map` in [[DATA-09]]"
---
# DATA-10 Ein Schlüssel ohne Wert

> Eine ungerade Zahl von Ausdrücken in `{…}` ist `E-FORM-03`.

Satz N31 zu P8 ([[ADR-0112]]).

```fuga finding=E-FORM-03@1
(let [m {"a" 1 "b"}] 1)
```

Wozu ein Ausdruck gehört, ist dann offen, und der Prüfer prüft jeden für sich ([[FIND-09]]); dass `2.5` weder zu den Schlüsseln passt noch zu den Werten, meldet er nicht:

```fuga finding=E-FORM-03@1
{"a" 1 2.5}
```

```fuga clean value=1
(let [m {"a" 1 "b" 2}] 1)
```
