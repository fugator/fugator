---
type: rule
id: FILE-54
title: "Was der Record nicht nennt"
status: decided
decisions:
  - "[[ADR-0133]]"
implementation: "`record_in` in [[FILE-55]]"
---
# FILE-54 Was der Record nicht nennt

> Namen, zu denen es kein Feld gibt, übergeht der Host.

Satz N54 zu P13 ([[ADR-0133]]). Zu P13. `raum` übergeht der Host:

```pycon
>>> termin = '(defrecord Termin (um TimeOfDay) (was String) (ort (Option String)))'
>>> read_file('termine.csv', 'was,raum,um\nFührung,7,18:00', '(List Termin)', termin)
'[(Termin :um 18:00:00 :was "Führung" :ort (None))]'
>>> read_file('a.json', '{"n": 1, "quelle": {"name": [null]}}', 'N', '(defrecord N (n Int))')
'(N :n 1)'
```
