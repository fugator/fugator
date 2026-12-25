---
type: rule
id: LINE-03
title: "Minuten und Sekunden"
status: decided
decisions:
  - "[[ADR-0145]]"
---
# LINE-03 Minuten und Sekunden

> In einer `Timeline` ist `m:ss` oder `h:mm:ss`, auch mit Bruchteilen der Sekunde, eine Zeit ab ihrem Anfang, und eine Zahl ist eine in Sekunden.

Aus T2 des Pakets ([[ADR-0145]], Karte 7: „A: Minuten und Sekunden, 4:30“). So steht es auf dem Ablaufzettel. Bei 3720 Sekunden, bei 12,5 und bei 13:

```fuga clean value=[0|1|2|3|4]
(Timeline stueck (Track n (Key 0 0) (Key 0:12.5 1) (Key 13.0 2) (Key 90:00 3) (Key 2:02:00.25 4)))
(let [n (fn [s] (track stueck.n (seconds s)))]
  [(n 12.4) (n 12.5) (n 13.0) (n 5400.0) (n 7320.25)])
```

Das ist eine Ausnahme von [[TIME-27]]: `18:30` sind hier achtzehn Minuten dreißig, überall sonst ist es halb sieben, auch als Wert eines `Key`:

```fuga clean value=[08:00:00|18:30:00]
(Timeline stueck (Track uhr (Key 0:00 08:00) (Key 18:30 18:30)))
[(track stueck.uhr (seconds 1109.0)) (track stueck.uhr (seconds 1110.0))]
```

```pycon
>>> [time_on(Atom(text, 1)) / SECOND for text in ('1:02:00', '0:12.5', '12.5', '4:30', '75:00', '-1', '-0.5')]
[3720.0, 12.5, 12.5, 270.0, 4500.0, -1.0, -0.5]
```

## Modell

```python
def time_on(node):
    """The time a leaf writes in a Timeline, in units of show time from its beginning, exactly (LINE-35); None where it writes
    none."""
    if is_number(node):
        number, parts, negative = exact(node.text)
        units = number * SECOND // parts
        return -units if negative else units
    clock, dot, fraction = node.text.partition('.')
    first, *others = clock.split(':')
    if not (len(others) in (1, 2) and of_digits(first) and all(two_digits(x) and digits(x) < 60 for x in others) and (of_digits(fraction) or not dot)):
        return None
    whole = digits(first)
    for x in others:
        whole = 60 * whole + digits(x)
    return digits(f'{whole}{fraction}') * SECOND // 10 ** len(fraction)
```
