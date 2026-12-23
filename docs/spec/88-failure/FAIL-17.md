---
type: rule
id: FAIL-17
title: "`Error`"
status: decided
decisions:
  - "[[ADR-0125]]"
---
# FAIL-17 `Error`

> `Error` ist ein eingebauter Record mit den Feldern `text` vom Typ `String` und `unfinished` vom Typ `Bool`; `unfinished` ist wahr, wenn der Wert an einem Loch fehlt, und sonst falsch.

## Modell

```python
of_the_library(None, '(defrecord Error (text String) (unfinished Bool))')
ERROR = Con('Error')


def error_of(lack):
    """The Error that says why a value is missing."""
    return Record('Error', (('text', lack.text), ('unfinished', lack.unfinished)))
```
