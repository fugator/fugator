---
type: rule
id: TEXT-12
title: "`format`"
status: decided
decisions:
  - "[[ADR-0112]]"
---
# TEXT-12 `format`

> `(format muster a …)` ist `muster`, von links gelesen, in dem jedes `{}` durch den Text des nächsten Arguments ersetzt ist.

Satz N7 zu P3 ([[ADR-0112]]). Zeile 55 von `31-daten` mit `n` = `"  Anna "` und Zeile 39 von SZ-05 mit 17:

```pycon
>>> run_program(read('(let [n "  Anna "] (format "Hallo {}" (upper (trim n))))'), 1)
['Hallo ANNA']
>>> run_program(read('(format "Besucher heute: {}" 17)'), 1)
['Besucher heute: 17']
>>> run_program(read('(format "{} von {}" 3 5)'), 1)
['3 von 5']
```

```fuga clean value="Hallo"
(format "Hallo")
```

Was ein Argument ergibt, wird nicht noch einmal gelesen:

```fuga clean value="{}!"
(format "{}!" "{}")
```

## Modell

```python
def pattern_parts(text):
    """The pattern read from the left: texts and between them the places, None for {} and n for {:.n}; None where a
    brace is wrong (TEXT-14)."""
    parts, i = [''], 0
    while i < len(text):
        two = text[i:i + 2]
        if two in ('{{', '}}'):
            parts[-1] += two[0]
            i += 2
        elif two == '{}':
            parts += [None, '']
            i += 2
        elif text[i:i + 3] == '{:.' and of_digits(text[i + 3:i + 4]) and text[i + 4:i + 5] == '}':
            parts += [int(text[i + 3]), '']
            i += 5
        elif text[i] in '{}':
            return None
        else:
            parts[-1] += text[i]
            i += 1
    return parts


def pattern_of(node):
    """The parts of the pattern of a format; None where it is not written so (TEXT-13, TEXT-14) or missing."""
    pattern = node.items[1] if len(node.items) > 1 else None
    return pattern_parts(string_of(pattern.text)) if pattern is not None and is_string(pattern) else None


@form('format')
def eval_format(node, env, run):
    parts, values = pattern_of(node), iter(evaluate(a, env, run) for a in node.items[2:])
    out = parts[0]
    for places, text in zip(parts[1::2], parts[2::2]):
        out += (shown(next(values)) if places is None else fixed(next(values), places)) + text
    return out
```
