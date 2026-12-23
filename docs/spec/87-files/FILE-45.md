---
type: rule
id: FILE-45
title: "Was die Meldung sagt"
status: decided
decisions:
  - "[[ADR-0133]]"
---
# FILE-45 Was die Meldung sagt

> Die Meldung dazu nennt Datei, Zeile und Grund.

Satz N45 zu F5 ([[ADR-0133]]). Zu F5. Die Zeile ist die, in der beginnt, was sich nicht lesen lässt; in einer Tabelle ist es die Zeile der Datei:

```pycon
>>> read_file('termine.csv', 'um\n18:00\n19:3o', '(List T)', '(defrecord T (um TimeOfDay))')
'termine.csv, Zeile 3: ‚19:3o‘ ist keine Uhrzeit'
>>> read_file('a.csv', 'text;n\n"zwei\nZeilen";1\nb;x', '(List T)', '(defrecord T (text String) (n Int))')
'a.csv, Zeile 4: ‚x‘ ist keine ganze Zahl'
>>> read_file('a.json', '[1,\r\n 2,\r 2.5]', '(List Int)')
'a.json, Zeile 3: ‚2.5‘ ist keine ganze Zahl'
```

Was dort steht und was es nicht ist:

```pycon
>>> for text, typ in (('1', 'String'), ('"1"', 'Float'), ('1', 'Bool'), ('null', 'Bool'), ('true', 'Int'), ('"morgen"', 'WallTime'), ('"31.2.2027"', 'Date'), ('[1]', 'Vec2'), ('[1, 2]', 'Vec3'), ('{}', '(List Int)'), ('[]', '(Map String Int)'), ('[]', 'P'), ('"Blau"', 'Farbe')):
...     print(read_file('a.json', text, typ if typ != 'String' else '(Option String)', '(defrecord P (x Int)) (defenum Farbe (Rot))'))
a.json, Zeile 1: ‚1‘ ist kein Text
a.json, Zeile 1: ‚1‘ ist keine Zahl
a.json, Zeile 1: ‚1‘ ist weder wahr noch falsch
a.json, Zeile 1: ‚null‘ ist weder wahr noch falsch
a.json, Zeile 1: ‚true‘ ist keine ganze Zahl
a.json, Zeile 1: ‚morgen‘ ist kein Zeitpunkt
a.json, Zeile 1: ‚31.2.2027‘ ist kein Datum
a.json, Zeile 1: eine Liste ist kein Vec2
a.json, Zeile 1: eine Liste ist kein Vec3
a.json, Zeile 1: ein Objekt ist keine Liste
a.json, Zeile 1: eine Liste ist kein Objekt
a.json, Zeile 1: eine Liste ist kein P
a.json, Zeile 1: ‚Blau‘ ist kein Fall von Farbe
```

## Modell

```python
def message(file, wrong):
    line, why = wrong.args
    return f'{file}, Zeile {line}: {why}'


def standing(part):
    """What stands at a place of a file, for a message."""
    if part.kind == 'word':
        return f'‚{next(word for word, value in JSON_WORDS.items() if value is part.value)}‘'
    if part.kind == 'long row':
        return f'eine Zeile mit {part.value} Zellen'                                          # FILE-58
    return {'list': 'eine Liste', 'object': 'ein Objekt'}.get(part.kind, f'‚{part.value}‘')
```
