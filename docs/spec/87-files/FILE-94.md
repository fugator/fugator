---
type: rule
id: FILE-94
title: "Ein Bild wird eine PNG-Datei"
status: decided
decisions:
  - "[[ADR-0133]]"
implementation: "`not_written` in [[FILE-91]]"
---
# FILE-94 Ein Bild wird eine PNG-Datei

> Ein Bild schreibt der Host als PNG; ein `WriteImage`, dessen Name nicht auf `.png` endet, ist `(Err …)`, und nichts ist geschrieben.

Satz N123 ([[ADR-0133]]). Aus dem zweiten Nachtrag des Pakets. Ohne den Satz läge unter `foto.jpg` ein PNG, oder jeder Host schriebe etwas anderes.

```pycon
>>> [written({}, 'fotos', WriteImage(name, None))[1].name for name in ('foto.png', 'a/foto.png', 'foto.jpg', 'foto', 'foto.PNG')]
['Ok', 'Ok', 'Err', 'Err', 'Err']
>>> written({}, 'fotos', WriteImage('foto.jpg', None))
({}, Case(name='Err', payload=('foto.jpg endet nicht auf .png',)))
```

Wie ein Text heißt, ist gleich:

```pycon
>>> written({}, 'fotos', WriteText('liste.html', 'x'))[0]
{'fotos/liste.html': 'x'}
```
