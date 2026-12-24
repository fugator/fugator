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

Satz N85 zu P16 ([[ADR-0133]]). So liest sie [[FILE-59]] zurück.

```pycon
>>> [quoted(cell, ',') for cell in ('a b', 'a,b', 'a;b', 'er sagt "ja"', 'zwei\nZeilen', 'zwei\rZeilen', '')]
['a b', '"a,b"', 'a;b', '"er sagt ""ja"""', '"zwei\nZeilen"', '"zwei\rZeilen"', '']
>>> quoted('a;b', ';'), quoted('3,5', ';')
('"a;b"', '3,5')
```

Eine Zeile, in der sonst kein Zeichen stünde, überginge der Host beim Lesen ([[FILE-58]]); dort stehen zwei Anführungszeichen:

```pycon
>>> programm = '(defrecord A (was String))\n(CsvLog p :file "a.csv" :type A :time false)\n(when (entered?) (send (A :was "") -> p))'
>>> log_file(programm, 2, 'p')['a.csv']
'was\n""\n'
>>> read_file('a.csv', 'was\n""\n', '(List A)', '(defrecord A (was String))')
'[(A :was "")]'
```

## Modell

```python
def line_of(tree, cells):
    separator = separator_at(tree)
    return (separator.join(quoted(cell, separator) for cell in cells) or '""') + '\n'


def quoted(cell, separator):
    return '"' + cell.replace('"', '""') + '"' if any(c in cell for c in (separator, '"', '\n', '\r')) else cell
```
