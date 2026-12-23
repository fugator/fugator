---
type: rule
id: TEXT-24
title: "`split`"
status: decided
decisions:
  - "[[ADR-0112]]"
---
# TEXT-24 `split`

> `(split s t)` ist die Liste der Teile von `s` vor, zwischen und hinter den Stellen, an denen `t` in `s` steht, von links gesucht und ohne Überlappung, auch der leeren.

Satz N71 zu P16 ([[ADR-0112]]). Kein Teil fällt weg, auch kein leerer; so stimmt die Zahl der Spalten:

```fuga clean value=["Anna"|"12"]
(split "Anna;12" ";")
```

```fuga clean value=["Anna"|""|"12"]
(split "Anna;;12" ";")
```

```fuga clean value=["a"|"b"|""]
(split "a\nb\n" "\n")
```

```fuga clean value=["a"|"b"]
(split (trim "a\nb\n") "\n")
```

```fuga clean value=["Anna"]
(split "Anna" ";")
```

```fuga clean value=[""]
(split "" ";")
```

Gesucht wird von links und ohne Überlappung:

```fuga clean value=[""|"a"]
(split "aaa" "aa")
```

`join` setzt es wieder zusammen ([[TEXT-23]]):

```fuga clean value="1.5"
(join (split "1,5" ",") ".")
```

```fuga finding=E-TYP-09@1
(split "Anna" 1)
```

```fuga finding=E-AUFRUF-01@1
(split "Anna")
```

## Modell

```python
list_signature('split', [STRING, STRING], list_type(STRING))


@form('split')
def eval_split(node, env, run):
    s, t = library_values('split', node, env, run)
    return Items(tuple(s.split(t)) if t else (s,))       # an empty separator cuts nothing (TEXT-25)
```
