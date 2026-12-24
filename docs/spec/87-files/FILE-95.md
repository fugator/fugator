---
type: rule
id: FILE-95
title: "Geschrieben wird UTF-8"
status: decided
decisions:
  - "[[ADR-0133]]"
---
# FILE-95 Geschrieben wird UTF-8

> Was der Host in eine Datei schreibt, ist UTF-8.

Satz N124 ([[ADR-0133]]). Aus dem zweiten Nachtrag des Pakets. Es ist, was der Host zuerst zu lesen versucht ([[FILE-62]]). Eine Marke der Byte-Reihenfolge schreibt er nur, wo [[FILE-84]] es sagt:

```pycon
>>> bytes_of('Süd €')
b'S\xc3\xbcd \xe2\x82\xac'
>>> bytes_of(log_file('(defrecord L (n Int))\n(CsvLog l :file "l.csv" :type L :time false :separator ";")\n1', 1, 'l')['l.csv'])
b'\xef\xbb\xbfn\n'
>>> [text_in_bytes(bytes_of(text)) == text for text in ('Süd', 'zwei\r\nZeilen', '')]
[True, True, True]
```

## Modell

```python
def bytes_of(text):
    """What the host writes for a text."""
    return text.encode('utf-8')
```
