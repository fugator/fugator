---
type: rule
id: FILE-78
title: "Datum und Uhrzeit von selbst davor"
status: decided
decisions:
  - "[[ADR-0133]]"
---
# FILE-78 Datum und Uhrzeit von selbst davor

> Hat `R` kein Feld vom Typ `WallTime` und steht nicht `:time false` dabei, ist die erste Spalte `time`, die Wanduhr im sendenden Tick.

Satz N78 zu F7 ([[ADR-0133]]). Zu F7, Karte 7 (Antwort A). `:time false` lässt die Spalte weg:

```pycon
>>> programm = '''(Gpio knopf :pin 17)
... (defrecord Besuch (nummer Int) (ort String) (dauer Float))
... (CsvLog protokoll :file "besucher.csv" :type Besuch :time false)
... (for-each [_ (port knopf pressed)]
...   (send (Besuch :nummer 1 :ort "Halle 2, Süd" :dauer 3.5) -> protokoll))
... ;; @ 0 wall-clock 2026-12-22T18:00:03+01:00
... ;; @ 2 knopf pressed'''
>>> print(log_file(programm, 3, 'protokoll')['besucher.csv'], end='')
nummer,ort,dauer
1,"Halle 2, Süd",3.5
```

Hat der Record ein Feld vom Typ `WallTime`, hat jemand an die Zeit gedacht, und es kommt keine zweite Spalte dazu:

```pycon
>>> programm = '''(defrecord Besuch (nummer Int) (zeit WallTime))
... (CsvLog protokoll :file "besucher.csv" :type Besuch :time true)
... (when (entered?) (send (Besuch :nummer 7 :zeit (wall-time 2026-12-24 18:00)) -> protokoll))
... ;; @ 0 wall-clock 2026-12-22T18:00:03+01:00'''
>>> print(log_file(programm, 2, 'protokoll')['besucher.csv'], end='')
nummer,zeit
7,2026-12-24 18:00:00
```

Es ist die Uhr des Ticks, der sendet, wie `wall-clock` dort ([[TIME-22]]); in einer Island, die Samples rechnet, zeigt sie also den Beginn ihres Blocks:

```pycon
>>> programm = '''(defrecord Laut (n Int))
... (CsvLog log :file "laut.csv" :type Laut)
... (defisland a :tick 48000 :block 480
...   (let [n (+ (prev n 0) 1)] (when (= n 240) (send (Laut :n n) -> log))))
... 1
... ;; @ 0 wall-clock 2026-12-22T18:00:02.996+01:00'''
>>> print(log_file(programm, 1, 'log')['laut.csv'], end='')
time,n
2026-12-22 18:00:02,240
```

Ohne die Uhr rechnet das Modell keine solche Zeile (Kasten `wall-clock` in [[74-time]]).

## Modell

```python
def has_time(tree, trees):
    """Does the file of a CsvLog begin with the column time?"""
    return not says(tree, ':time', 'false') and all(text_of(typ) != 'WallTime' for f, typ in fields_of_a_log(tree, trees))


@dataclass(frozen=True)
class Beginning:
    """The clock of a tick that began at this time."""
    at: int

    def begins(self, k):
        return self.at


def turn_at(islands, at):
    """What the text of a value reads of a tick that began at this time (TIME-43)."""
    return Run({}, {}, island=Turn('main', 0, Beginning(at), 0, islands=islands))


AT_BEGIN.append('CsvLog')
```
