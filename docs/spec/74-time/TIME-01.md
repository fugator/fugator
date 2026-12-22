---
type: rule
id: TIME-01
title: "`ShowTime` und `Duration`"
status: decided
decisions:
  - "[[ADR-0088]]"
---
# TIME-01 `ShowTime` und `Duration`

> Die Bibliothek hat die Typen `ShowTime`, einen Zeitpunkt der Show, und `Duration`, eine Spanne, beide in Einheiten zu 1/254.016.000.000 Sekunde.

Satz N58, mit der Antwort A auf Karte 1 ([[ADR-0088]]). Die Einheit ist die der Show-Zeit ([[ISLAND-01]]). Den Zeitpunkt nennt die Karte `ShowTime`, nicht `Time`.

```fuga clean value=()
(defrecord Lauf (t Duration))
(nothing)
```

Einen Typ `Time` nennt kein Satz. Erst wenn die Bibliothek alle ihre Namen nennt, ist er ein Fehler nach [[TYPE-09]]; bis dahin hält das Modell an ihm an wie an jedem solchen Namen (W4):

```fuga clean open=library
(defrecord Stueck (since Time))
(nothing)
```

## Modell

```python
SHOW_TIME, DURATION = Con('ShowTime'), Con('Duration')
LIBRARY_TYPES.update({'ShowTime': SHOW_TIME, 'Duration': DURATION})
HOLDS.update({'ShowTime': lambda value, args, holds: isinstance(value, ShowTime) and not args,
              'Duration': lambda value, args, holds: isinstance(value, Duration) and not args})
ARITHMETIC.update({'ShowTime', 'Duration'})
EQUAL.update({'ShowTime', 'Duration'})
```
