---
type: rule
id: FILE-60
title: "Das Trennzeichen"
status: decided
decisions:
  - "[[ADR-0133]]"
---
# FILE-60 Das Trennzeichen

> Das Trennzeichen einer Tabelle ist das häufigste unter Komma, Semikolon und Tabulator außerhalb der Anführungszeichen ihrer ersten Zeile, bei Gleichstand das erste in dieser Folge.

Satz N60 zu P13 ([[ADR-0133]]). Ein deutsches Excel schreibt Semikolons, ein englisches Kommas:

```pycon
>>> [separator_of(text) for text in ('um;was;ort', 'um,was', 'um\twas\tort', 'Größe, Farbe;Preis, netto;Zahl;a', 'um', 'a;b,c', 'a\tb;c')]
[';', ',', '\t', ';', ',', ',', ';']
>>> [separator_of(text) for text in ('"a,b,c";d', '\r\na;b\n1,2,3', '"a\n,,";b\n1,2,3')]
[';', ';', ';']
```

```pycon
>>> read_file('a.csv', 'was,um\nFührung,18:00', '(List T)', '(defrecord T (um TimeOfDay) (was String))')
'[(T :um 18:00:00 :was "Führung")]'
```

Ein Anführungszeichen mitten in einer Zelle öffnet nichts ([[FILE-59]]):

```pycon
>>> [separator_of(text) for text in ('5" Rohr;was', 'a "b,c" d;e;f', '"a ""b;c;d"" e",f', 'a;"b;c;d",e,f')]
[';', ';', ',', ',']
```

## Modell

```python
def separator_of(text):
    """What separates the cells of a table, from its first line with a character. A quote opens only at the beginning of
    a cell, and right behind one that closed (FILE-59)."""
    outside, quoted, opens = '', False, True
    for c in text.lstrip('\r\n'):
        if c in '\r\n' and not quoted:
            break
        if c == '"' and (quoted or opens):
            quoted, opens = not quoted, True
        elif not quoted:
            outside, opens = outside + c, c in ',;\t'
    return max((',', ';', '\t'), key=outside.count)
```
