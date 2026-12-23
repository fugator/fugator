---
type: rule
id: FILE-53
title: "Wann ein Name ein Feld meint"
status: decided
decisions:
  - "[[ADR-0133]]"
---
# FILE-53 Wann ein Name ein Feld meint

> Ein Name in einer Datei meint ein Feld, wenn beide ohne Leerzeichen, `-` und `_` und in Kleinbuchstaben gleich sind.

Satz N53 zu P13 ([[ADR-0133]]). Zu P13. `max-temp` nimmt „max_temp“, „maxTemp“ und „Max Temp“:

```pycon
>>> [folded(name) for name in ('max-temp', 'max_temp', 'maxTemp', 'Max Temp', 'max.temp', 'Größe')]
['maxtemp', 'maxtemp', 'maxtemp', 'maxtemp', 'max.temp', 'größe']
>>> read_file('a.csv', 'Max Temp\n21', '(List T)', '(defrecord T (max-temp Int))')
'[(T :max-temp 21)]'
>>> read_file('a.json', '{"max_temp": 21}', 'T', '(defrecord T (max-temp Int))')
'(T :max-temp 21)'
```

## Modell

```python
def folded(name):
    """A name as the names of a file are compared."""
    return ''.join(c for c in name if c not in ' -_').lower()
```
