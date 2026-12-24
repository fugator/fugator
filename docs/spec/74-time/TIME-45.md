---
type: rule
id: TIME-45
title: "Text im Muster"
status: decided
decisions:
  - "[[ADR-0133]]"
implementation: "`time_pattern` in [[TIME-44]]"
---
# TIME-45 Text im Muster

> Was in `muster` zwischen zwei `'` steht, steht für sich.

Satz N118 zu P4 ([[ADR-0133]]).

```fuga clean value=true
(= (format-time 18:30 "HH:mm 'Uhr'") "18:30 Uhr")
```

Ein einzelnes `'` steht nicht zwischen zweien und ist ein Zeichen wie jedes andere, das kein Buchstabe ist:

```fuga clean value="18'30"
(format-time 18:30 "HH'mm")
```

```pycon
>>> time_pattern("d. 'Tag' M'")
[('d', False), ('.', True), (' ', True), ('Tag', True), (' ', True), ('M', False), ("'", True)]
>>> time_pattern("''H''m")
[('', True), ('H', False), ('', True), ('m', False)]
```
