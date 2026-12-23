---
type: rule
id: FILE-82
title: "Eine Datei mit anderen Spalten"
status: decided
decisions:
  - "[[ADR-0133]]"
---
# FILE-82 Eine Datei mit anderen Spalten

> Nennt die erste Zeile einer vorhandenen Datei andere Spalten, benennt der Host sie um und beginnt eine neue.

Satz N82 zu P16 ([[ADR-0133]]). In `besucher.csv` stand schon eine Tabelle mit weniger Spalten; sie heißt danach `besucher-1.csv`:

```pycon
>>> programm = '''(Gpio knopf :pin 17)
... (defrecord Besuch (nummer Int) (ort String) (dauer Float))
... (CsvLog protokoll :file "besucher.csv" :type Besuch)
... (for-each [_ (port knopf pressed)]
...   (send (Besuch :nummer 1 :ort "Halle 2, Süd" :dauer 3.5) -> protokoll))
... ;; @ 0 wall-clock 2026-12-22T18:00:03+01:00
... ;; @ 2 knopf pressed'''
>>> files = log_file(programm, 3, 'protokoll', 'time,nummer'+chr(10)+'2026-12-21 10:00:00,7'+chr(10))
>>> sorted(files), files['besucher.csv'].splitlines()[0], files['besucher-1.csv']
(['besucher-1.csv', 'besucher.csv'], 'time,nummer,ort,dauer', 'time,nummer\n2026-12-21 10:00:00,7\n')
```

Gibt es diese Datei schon, nimmt der Host die nächste Zahl. In eine leere Datei schreibt er die Spalten:

```pycon
>>> [free_name(path, files) for path, files in (('a/b.csv', []), ('a/b.csv', ['a/b-1.csv', 'a/b-2.csv']), ('log', []), ('a.b/log', []))]
['a/b-1.csv', 'a/b-3.csv', 'log-1', 'a.b/log-1']
>>> log_file('(defrecord L (n Int))\n(CsvLog l :file "l.csv" :type L :time false)\n1', 1, 'l', '')
{'l.csv': 'n\n'}
```

Eine, die mit einem anderen Trennzeichen geschrieben ist, hat für den Host auch andere Spalten:

```pycon
>>> sorted(log_file('(defrecord L (n Int) (m Int))\n(CsvLog l :file "l.csv" :type L :time false)\n1', 1, 'l', 'n;m'))
['l-1.csv', 'l.csv']
>>> log_file('(defrecord L (n Int) (m Int))\n(CsvLog l :file "l.csv" :type L :time false :separator ";")\n1', 1, 'l', '\ufeffn;m\n')
{'l.csv': '\ufeffn;m\n'}
```

## Modell

```python
def begun(files, tree, trees):
    """The files after the host has opened that of a CsvLog, with these there before: it ends with a whole line, and its
    first line names the columns."""
    path, names, there = path_of(tree), columns(tree, trees), files.get(path_of(tree), '')
    try:
        rows = table_of(there.removeprefix(BYTE_ORDER), separator_at(tree))
    except Unreadable:                                                                                       # FILE-97
        rows = []
    if rows and rows[0][1] == names:
        return {**files, path: there if there.endswith('\n') else there + '\n'}
    aside = {free_name(path, files): there} if there else {}
    return {**files, **aside, path: BYTE_ORDER * (separator_at(tree) == ';') + line_of(tree, names)}              # FILE-81, FILE-84


BYTE_ORDER = '\ufeff'


def free_name(path, files):
    """The first of name-1.csv, name-2.csv and so on that is not there."""
    folder, slash, name = path.rpartition('/')
    stem, point, ending = name.rpartition('.')
    stem, ending = (stem, point + ending) if point else (name, '')
    return next(new for new in (f'{folder}{slash}{stem}-{k}{ending}' for k in itertools.count(1)) if new not in files)
```
