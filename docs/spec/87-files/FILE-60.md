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

Satz N60 zu P13 ([[ADR-0133]]). Zu P13. Ein deutsches Excel schreibt Semikolons, ein englisches Kommas:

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

## Modell

```python
def separator_of(text):
    """What separates the cells of a table, from its first line with a character: a quote there opens or closes."""
    outside, quoted = '', False
    for c in text.lstrip('\r\n'):
        if c in '\r\n' and not quoted:
            break
        quoted = quoted != (c == '"')
        outside += '' if quoted else c
    return max((',', ';', '\t'), key=outside.count)
```
