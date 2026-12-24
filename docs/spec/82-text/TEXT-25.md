---
type: rule
id: TEXT-25
title: "Ein leerer Trenner"
status: decided
decisions:
  - "[[ADR-0112]]"
implementation: "`eval_split` in [[TEXT-24]]"
---
# TEXT-25 Ein leerer Trenner

> `(split s "")` ist die Liste, in der nur `s` steht.

Satz N72 zu P16 ([[ADR-0112]]).

```fuga clean value=["Anna"]
(split "Anna" "")
```

```fuga clean value=[""]
(split "" "")
```
