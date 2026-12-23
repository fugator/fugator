---
type: rule
id: FILE-90
title: "Ersetzt erst, wenn sie ganz ist"
status: decided
decisions:
  - "[[ADR-0133]]"
---
# FILE-90 Ersetzt erst, wenn sie ganz ist

> Eine Datei, die es schon gibt, ist ersetzt; bis die neue ganz geschrieben ist, bleibt die alte.

Satz N90 zu P17 ([[ADR-0133]]). Zu W7. Wer den Ordner beim Schreiben liest oder nach einem Stromausfall wieder startet, sieht einen dieser Stände, nie einen halben Text:

```pycon
>>> [files.get('fotos/a.txt') for files in seen_meanwhile({'fotos/a.txt': 'alt'}, 'fotos', WriteText('a.txt', 'neu'))]
['alt', 'neu']
>>> seen_meanwhile({}, 'fotos', WriteText('a.txt', 'neu'))
[{}, {'fotos/a.txt': 'neu'}]
```

## Modell

```python
def seen_meanwhile(files, folder, message):
    """What stands in the folder, one after the other, while the host writes: the old, then the new."""
    return [files, written(files, folder, message)[0]]
```
