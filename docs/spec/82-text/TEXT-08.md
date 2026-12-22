---
type: rule
id: TEXT-08
title: "Der Text eines Werts"
status: decided
decisions:
  - "[[ADR-0112]]"
---
# TEXT-08 Der Text eines Werts

> Der Text eines `String` ist er selbst, der eines `Int` seine Ziffern, mit einem Minus davor unter null, der eines `Bool` `true` oder `false`, der eines `Keyword` das Keyword mit seinem Doppelpunkt und der eines Falls sein Name.

Satz N12 zu P2 ([[ADR-0112]]). Der Text eines Falls steht ohne die Klammern, die er im Programm hat:

```fuga clean value="Finale"
(defenum Akt (Intro) (Finale))
(str (Finale))
```

```fuga clean value="-3"
(str -3)
```

```fuga clean value="true"
(str (< 1 2))
```

```fuga clean value=":closed"
(str :closed)
```

```fuga clean value="Julia"
(str "Julia")
```

In einem Programm aus mehreren Modulen ist es der Name, wie sein Modul ihn schreibt:

```pycon
>>> shown(Case('Finale{1}', ()), None)
'Finale'
```

## Modell

```python
def shown(value, node):
    """The text of a value (TEXT-07)."""
    if isinstance(value, Case):
        return written_name(value.name)
    if isinstance(value, bool):
        return 'true' if value else 'false'
    if isinstance(value, Keyword):
        return value.text
    if isinstance(value, float):
        return text_of_float(value)
    if not isinstance(value, (int, str)):                # from a port (box signatures in 20-expressions)
        not_modelled('signatures', f'der Text von {show_value(value)} in Zeile {node.line}')
    return str(value)
```
