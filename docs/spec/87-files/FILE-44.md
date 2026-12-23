---
type: rule
id: FILE-44
title: "Eine Datei gilt ganz oder gar nicht"
status: decided
decisions:
  - "[[ADR-0133]]"
---
# FILE-44 Eine Datei gilt ganz oder gar nicht

> Lässt sich ein Teil einer Datei nicht nach ihrem Typ lesen, gilt ihr ganzer Inhalt nicht.

Satz N44 zu F5 ([[ADR-0133]]). Zu F5, Karte 5 (Antwort A). Um 17:50 speichert jemand eine Tabelle mit einem Buchstaben, wo eine Null stehen sollte. Es gilt weiter der alte Stand, und `ok?` ist falsch ([[FILE-69]]):

```pycon
>>> termin = '(defrecord Termin (um TimeOfDay) (was String) (ort (Option String)))'
>>> alt = value_in_file('termine.csv', 'um;was\n18:00;Führung\n20:00;Lesung', '(List Termin)', termin)
>>> stand, ok, meldung = saved(alt, 'termine.csv', 'um;was\n18:00;Führung\n19:3o;Konzert\n21:00;Nachtführung', '(List Termin)', termin)
>>> [dict(t.fields)['was'] for t in stand], ok, meldung
(['Führung', 'Lesung'], False, 'termine.csv, Zeile 3: ‚19:3o‘ ist keine Uhrzeit')
>>> stand, ok, meldung = saved(stand, 'termine.csv', 'um;was\n18:00;Führung\n19:30;Konzert', '(List Termin)', termin)
>>> [dict(t.fields)['was'] for t in stand], ok, meldung
(['Führung', 'Konzert'], True, None)
```

Auch in JSON hält ein falscher Teil die ganze Datei auf:

```pycon
>>> saved(0, 'a.json', '[1, 2, "3"]', '(List Int)')
(0, False, 'a.json, Zeile 1: ‚3‘ ist keine ganze Zahl')
```

## Modell

```python
def saved(before, file, text, typ, program=''):
    """(what a File gives, whether ok? holds, the message) once this text is saved in its file; before: what it gave until then."""
    try:
        return value_in_file(file, text, typ, program), True, None
    except Unreadable as wrong:
        return before, False, message(file, wrong)
```
