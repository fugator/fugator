---
type: rule
id: NATIVE-19
title: "`delay` liegt in `core`"
status: decided
decisions:
  - "[[ADR-0131]]"
---
# NATIVE-19 `delay` liegt in `core`

> `delay` liegt in `core`.

Satz N19 ([[ADR-0131]]), wie `history` und `smooth` ([[STATE-01]]).

```fuga clean value=1,1,1
(use core :as c)
(c/delay 1 0.05)
```

```fuga finding=E-NAME-07@2
(use time :as c)
(c/delay 1 0.05)
```

Ein eigener Operator desselben Namens verdeckt den der Bibliothek ([[DEFOP-08]]):

```fuga clean value=6
(defop delay [(x Int) (n Int)] -> Int (* x n))
(delay 2 3)
```

## Modell

```python
LIBRARY_MODULES['core'].add('delay')
```
