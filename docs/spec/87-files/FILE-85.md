---
type: rule
id: FILE-85
title: "Eine Zelle in Anführungszeichen"
status: decided
decisions:
  - "[[ADR-0133]]"
---
# FILE-85 Eine Zelle in Anführungszeichen

> Eine Zelle, in der ein Trennzeichen, ein Anführungszeichen oder ein Zeilenwechsel steht, steht in Anführungszeichen.

Satz N85 zu P16 ([[ADR-0133]]). Zu P16. So liest sie [[FILE-59]] zurück.

```pycon
>>> [quoted(cell, ',') for cell in ('a b', 'a,b', 'a;b', 'er sagt "ja"', 'zwei\nZeilen', 'zwei\rZeilen', '')]
['a b', '"a,b"', 'a;b', '"er sagt ""ja"""', '"zwei\nZeilen"', '"zwei\rZeilen"', '']
>>> quoted('a;b', ';'), quoted('3,5', ';')
('"a;b"', '3,5')
```

## Modell

```python
def line_of(tree, cells):
    separator = separator_at(tree)
    return separator.join(quoted(cell, separator) for cell in cells) + '\n'


def quoted(cell, separator):
    return '"' + cell.replace('"', '""') + '"' if any(c in cell for c in (separator, '"', '\n', '\r')) else cell
```
