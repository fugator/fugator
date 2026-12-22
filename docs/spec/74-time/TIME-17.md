---
type: rule
id: TIME-17
title: "seconds eines Int jenseits des Bereichs"
status: decided
decisions:
  - "[[ADR-0099]]"
implementation: "`duration_of_int` in [[TIME-17]] gibt die nähere Grenze von `Duration`, wo x Sekunden außerhalb liegen"
---
# TIME-17 `seconds` eines `Int` jenseits des Bereichs

> Liegen x Sekunden eines `Int` x außerhalb des Bereichs von `Duration`, ist `(seconds x)` die nähere Grenze.

Aus F1, Teil 2, Antwort (a) ([[ADR-0099]], ohne Karte): wie [[LIB-25]] für eine `Float`. Wer `(seconds 40000000)` schreibt, meint eine sehr lange Zeit, keine negative. `(seconds x)` ist damit eine Umwandlung und keine Rechnung mit Zeiten, die nach [[TIME-07]] umliefe. Der Bereich reicht bis 36.310.201 Sekunden, gut 420 Tage; dazu gibt es eine Warnung ([[TIME-18]]).

```fuga clean value=true
(= (seconds 40000000) (seconds 50000000))
```

```fuga clean value=false
(< (seconds 40000000) (seconds 0))
```

```fuga clean value=36310200.0
(seconds (seconds 40000000))
```

```fuga clean value=true
(< (seconds -40000000) (seconds -36310200))
```

```fuga clean value=-36310200.0
(seconds (seconds -40000000))
```

Die Grenzen sind die einer `Duration` ([[TIME-07]]): Die obere liegt um eine Einheit näher an der Null als die untere, und beide zusammen sind minus eine Einheit, ein Viertel einer Billionstel Sekunde:

```fuga clean value=true
(= (+ (seconds 40000000) (seconds -40000000)) (seconds -0.000000000004))
```

Innerhalb des Bereichs bleibt es bei x Sekunden ([[TIME-09]]):

```fuga clean value=false
(= (seconds 36310201) (seconds 40000000))
```

## Modell

```python
def duration_of_int(n):
    """n seconds as a Duration; outside its range the nearer bound."""
    return Duration(max(-2**63, min(2**63 - 1, n * SECOND)))
```
