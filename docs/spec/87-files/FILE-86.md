---
type: rule
id: FILE-86
title: "Wenn der Host nicht schreiben kann"
status: decided
decisions:
  - "[[ADR-0133]]"
---
# FILE-86 Wenn der Host nicht schreiben kann

> Kann der Host nicht schreiben, ist `(ok? p)` falsch, und er hält die letzten 10 000 Zeilen fest, bis er es wieder kann.

Satz N86 zu P16 ([[ADR-0133]]). Zu P16. Ob er es kann, sagt im Drehbuch die Zeile `:gone` oder `:back`, wie an jedem Gerät ([[DEVICE-44]]):

```fuga clean value=true,true,false,true
(Gpio knopf :pin 17)
(defrecord Besuch (nummer Int) (ort String) (dauer Float))
(CsvLog protokoll :file "besucher.csv" :type Besuch)
(ok? protokoll)
;; @ 2 protokoll :gone
;; @ 4 protokoll :back
```

Der USB-Stick wird gezogen und nach einer Stunde wieder gesteckt: Keine der 200 Zeilen fehlt. `False` heißt hier, dass der Host ab jetzt nicht schreiben kann:

```pycon
>>> len(in_the_file([0, False, *range(1, 200), True])), in_the_file(['a', False, 'b', True, 'c', False, 'd'])
(200, ['a', 'b', 'c'])
>>> late = in_the_file(['a', False, *range(10_002), True])
>>> len(late), late[:3], late[-1]
(10001, ['a', 2, 3], 10001)
```

## Modell

```python
def in_the_file(events):
    """The lines in a file after these events: a line that is sent, or True and False, whether the host can write from now on."""
    can_write, waiting, file = True, [], []
    for event in events:
        if event is True or event is False:
            can_write = event
        else:
            waiting = (waiting + [event])[-10_000:]
        if can_write:
            file, waiting = file + waiting, []
    return file
```
