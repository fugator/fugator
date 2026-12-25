---
type: rule
id: LETTER-16
title: "Was Leerraum ist"
status: decided
decisions:
  - "[[ADR-0161]]"
---
# LETTER-16 Was Leerraum ist

> Leerraum ist, was nach Unicode Leerraum ist (White_Space), außer den geschützten Leerzeichen U+00A0 und U+202F.

Satz N16 zu P3 ([[ADR-0161]]), wie bei `trim` ([[TEXT-22]]), ohne die zwei, die eine Zahl bei ihrer Einheit halten. An einem geschützten Leerzeichen bricht eine Zeile nicht, und am Ende einer Zeile zählt es:

```pycon
>>> str(set_text('5\u00a0m', {':size': 1.0, ':width': 2.0}, None)), str(set_text('5 m', {':size': 1.0, ':width': 2.0}, None))
('Satz[1.0|5@-1.0/0.0|m@-0.5/-1.0]', 'Satz[1.0|5@-0.5/0.0|m@-0.5/-1.0]')
>>> str(set_text('5\u202f', {':size': 1.0}, None)), str(set_text('5\u3000', {':size': 1.0}, None))
('Satz[1.0|5@-1.0/-0.5]', 'Satz[1.0|5@-0.5/-0.5]')
```

## Modell

```python
SPACE = set(WHITE_SPACE) - {'\u00a0', '\u202f'}
```
