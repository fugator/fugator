---
type: rule
id: FILE-89
title: "Ein Ereignis für jede Datei"
status: decided
decisions:
  - "[[ADR-0133]]"
implementation: "`written` in [[FILE-88]] gibt das Event"
---
# FILE-89 Ein Ereignis für jede Datei

> Ist eine Datei geschrieben oder nicht zu schreiben, liefert `(port f results)` ein Event `(Ok name)` oder `(Err fehler)`.

Satz N89 zu P17 ([[ADR-0133]]). Ein Name, den es zweimal gibt, gibt zwei Ereignisse:

```pycon
>>> [show_value(written({}, 'fotos', WriteText('a.txt', 'x'), fault)[1]) for fault in (None, 'der Datenträger ist voll')]
['(Ok "a.txt")', '(Err (Error :text "der Datenträger ist voll" :unfinished false))']
>>> written({'fotos/a.txt': 'alt'}, 'fotos', WriteText('a.txt', 'x'), 'der Datenträger ist voll')[0]
{'fotos/a.txt': 'alt'}
```

Es kommt wie jedes Event frühestens einen Tick später ([[ISLAND-03]]). In einem Programm schreibt das Modell nichts, und kein Ereignis kommt:

```fuga clean value=0 effects=WriteText["a.txt"|"x"]->fotos
(Folder fotos :folder "fotos/")
(send (WriteText "a.txt" "x") -> fotos)
(count (port fotos results))
```
