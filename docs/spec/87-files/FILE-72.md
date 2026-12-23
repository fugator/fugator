---
type: rule
id: FILE-72
title: "Eine Datei, die fehlt"
status: decided
decisions:
  - "[[ADR-0133]]"
---
# FILE-72 Eine Datei, die fehlt

> Fehlt eine Datei oder kann der Host sie nicht lesen, gibt `check` den Hinweis `W-HINWEIS-24`.

Satz N72 zu P12 ([[ADR-0133]]). Zu P12. Das Programm startet trotzdem: Ein Bild ist durchsichtig, ein Ton still, eine Tabelle ihr `:else`. Der Prüfer des Modells sieht keine Dateien; `missing_files` bekommt, welche da sind und sich lesen lassen:

```pycon
>>> text = '(Video film :file "wal.mp4")\n(Images bilder :folder "fotos/" :watch true)\n(File a :file "a.txt" :type String :else "" :watch true)\n(Sound gong)'
>>> [(f.code, f.line, f.text) for f in missing_files(text, ['wal.mp4', 'fotos/b.jpg'])]
[('W-HINWEIS-24', 3, 'a: a.txt fehlt oder ist nicht zu lesen')]
>>> [f.line for f in missing_files(text, [])], [f.line for f in missing_files(text, ['wal.mp4', 'fotos/b.jpg', 'a.txt'])]
([1, 2, 3], [])
```

Was das Programm schreibt, muss nicht da sein:

```pycon
>>> missing_files('(Folder fotos :folder "fotos/")\n(defrecord R (n Int))\n(CsvLog log :file "log.csv" :type R)', [])
[]
```

## Modell

```python
def missing_files(text, there):
    """The hints for a program where only the files with these paths are there and can be read."""
    facts = gather(read(text))
    return [Finding('W-HINWEIS-24', tree.line, f'{given_name(tree)}: {path_of(tree)} fehlt oder ist nicht zu lesen')
            for tree in facts.notes.get('devices', []) if from_a_file(tree) and path_of(tree) is not None and not is_there(path_of(tree), there)]
```
