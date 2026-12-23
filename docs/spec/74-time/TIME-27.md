---
type: rule
id: TIME-27
title: "Ein Blatt, das eine Uhrzeit ist"
status: decided
decisions:
  - "[[ADR-0133]]"
---
# TIME-27 Ein Blatt, das eine Uhrzeit ist

> Ein Blatt `hh:mm` oder `hh:mm:ss` ist eine `TimeOfDay`, wenn es diese Uhrzeit gibt.

Satz N99 zu F3 ([[ADR-0133]]). Karte 3: genau so, wie man sie liest. [[READ-20]] lässt solche Blätter deshalb zu, wo sie eine Uhrzeit oder ein Tag sind.

```fuga clean value=18:30:00
18:30
```

```fuga clean value=08:00:05
08:00:05
```

`24:00` und `18:60` gibt es nicht, und `8:30` ist nicht so geschrieben; aus einem Text liest [[TIME-42]] auch das:

```fuga finding=E-BLATT-01@1
[24:00 1]
```

```fuga finding=E-BLATT-01@1
(let [a 18:60] 1)
```

```fuga finding=E-BLATT-01@1
(let [a 8:30] 1)
```

```fuga finding=E-BLATT-01@1
(let [a 18:30:60] 1)
```

```fuga finding=E-BLATT-01@1
(let [a 18:30:0] 1)
```

Mit einer Dauer verwechselt der Prüfer sie nicht:

```fuga finding=E-TYP-09@1
(+ now 00:10)
```

## Modell

```python
def two_digits(text):
    return len(text) == 2 and of_digits(text)


def time_written(text):
    """The TimeOfDay a text writes as hh:mm or hh:mm:ss; None where there is none such."""
    parts = text.split(':')
    if len(parts) not in (2, 3) or not all(two_digits(part) for part in parts):
        return None
    h, m, s = (*map(int, parts), 0)[:3]
    return TimeOfDay((3600 * h + 60 * m + s) * 10**6) if h < 24 and m < 60 and s < 60 else None


LEAVES['TimeOfDay'] = time_written
```
