---
type: rule
id: LAG-28
title: "Im Drehbuch: ein Bildschirm"
status: decided
decisions:
  - "[[ADR-0181]]"
---
# LAG-28 Im Drehbuch: ein Bildschirm

> Im Drehbuch heißt `;; @ k g :shows r`: Ab dem Tick k von `show` zeigt der Bildschirm des `Output` g r Bilder in der Sekunde; bei 0 zeigt er keines.

Satz D4 ([[ADR-0181]]). Ohne eine solche Zeile hat das Beispiel keinen Bildschirm, und `main` rechnet 60-mal ([[LAG-25]]). Eine Aufnahme schreibt sie mit, sonst spielte sie einen Abend mit 144 Bildern nicht nach ([[LAG-29]]). `r` ist eine Zahl ab 0, genau so, wie sie dasteht; `59.94` ist 5994 Hundertstel:

```pycon
>>> def zeile(name, rest, text='(Venue Foyer (Output wand :display 1))'):
...     try:
...         return showing(name, rest, read(text))
...     except ValueError as why:
...         return str(why)
>>> [zeile('wand', r) for r in ('144', '59.94', '0', '', '-1')]
[(144, 1), (5994, 100), (0, 1), 'nichts ist keine Zahl ab 0', '-1 ist keine Zahl ab 0']
>>> zeile('main', '144', '(let [n 1] n)')
(144, 1)
>>> zeile('main', '144'), zeile(None, '144')
('main ist kein Bild-Ausgang des Programms', 'nichts ist kein Bild-Ausgang des Programms')
```

## Modell

```python
def showing(name, text, trees):
    sink = island_heads(trees).sinks.get(name)
    if sink is None or sink.what != 'image':
        raise ValueError(f'{name or "nichts"} ist kein Bild-Ausgang des Programms')
    return positive(text, zero=True)


def shows_pictures(islands, line):
    islands.host.screens.append((SHOW.time(line.k), line.word, line.value if line.value[0] else None))
    display_clock(islands)


HOST_LINES[':shows'] = showing, shows_pictures
```
