---
type: rule
id: LETTER-11
title: "Tabulator und Steuerzeichen"
status: decided
decisions:
  - "[[ADR-0161]]"
---
# LETTER-11 Tabulator und Steuerzeichen

> Ein Tabulator steht wie ein Leerzeichen, und jedes andere Steuerzeichen, als wäre es nicht da.

Satz N11 zu P3 ([[ADR-0161]]). Ein Text aus einer Datei von Windows hat U+000D vor jedem U+000A und steht da wie der aus [[LETTER-10]]:

```pycon
>>> str(set_text('a\r\nb', {':size': 1.0}, None))
'Satz[1.0|a@-0.5/0.0|b@-0.5/-1.0]'
>>> str(set_text('a\tb', {':size': 1.0}, None)) == str(set_text('a b', {':size': 1.0}, None))
True
>>> str(set_text('a\x00\x1f\x7f\x85\x9f', {':size': 1.0}, None))
'Satz[1.0|a@-0.5/-0.5]'
```

Was hinter einem solchen Zeichen steht, kann sich mit dem davor zu einem Zeichen verbinden, als stünde es daneben:

```pycon
>>> [sign for sign, level in paragraphs('e\x01\u0301', None)[0]] == ['e\u0301']
True
```

## Modell

```python
def without_controls(s):
    """The text with a space for each tabulator and without the other control characters but the line feed."""
    return ''.join(c for c in s.replace('\t', ' ') if c == '\n' or not (c < ' ' or '\x7f' <= c <= '\x9f'))
```
