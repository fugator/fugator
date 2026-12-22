---
type: rule
id: TEXT-26
title: "`parse-int`"
status: decided
decisions:
  - "[[ADR-0112]]"
---
# TEXT-26 `parse-int`

> `(parse-int s)` ist `(Some n)`, wenn `(trim s)` eine Zahl ohne Punkt nach [[READ-06]] ist und `n` ihr Wert, und sonst `(None)`.

Satz N73 zu P17 und W7, Antwort A auf Karte 7 ([[ADR-0112]]).

```fuga clean value=12
(or-else (parse-int "12") 0)
```

```fuga clean value=[-3|7]
[(or-else (parse-int "-3") 0) (or-else (parse-int "007") 0)]
```

Leerraum an den Enden zählt nicht; eine Datei von einem Windows-Rechner lässt an jeder Zeile ein U+000D stehen:

```fuga clean value=12
(or-else (parse-int " 12\r") 0)
```

```fuga clean value=[true|true|true|true|true]
(for-each [s ["12.0" "1 000" "+5" "" "-"]] (is-none (parse-int s)))
```

Eine leere Spalte zählt so als 0 (Nachtrag 3):

```fuga clean value=19
(sum (for-each [t (split "12,,7" ",")] (or-else (parse-int t) 0)))
```

```fuga clean value="Zahl"
(match (parse-int "7") ((Some n) "Zahl") ((None) "keine"))
```

Eine `Option` ist keine Zahl, und nur ein Text wird gelesen:

```fuga finding=E-TYP-09@1
(+ (parse-int "7") 1)
```

```fuga finding=E-TYP-09@1
(parse-int 12)
```

## Modell

```python
list_signature('parse-int', [STRING], option(INT))


@form('parse-int')
def eval_parse_int(node, env, run):
    return some_or_none([n for n in read_number('parse-int', node, env, run, lambda text: '.' not in text, int) if n == wrap(n)])


def read_number(head, node, env, run, takes, value):
    """[value of the text], or [] where it is no number of the kind that takes says."""
    (s,) = library_values(head, node, env, run)
    text = trimmed(s, node)
    return [value(text)] if is_number(Atom(text, node.line)) and takes(text) else []
```
