---
type: rule
id: FALLBACK-14
title: "Eine Kette, die nicht mit Halten beginnt"
status: proposed
decisions:
  - "[[ADR-0176]]"
---
# FALLBACK-14 Eine Kette, die nicht mit Halten beginnt

> Eine Kette, die nicht mit `:hold` oder `:last-frame` beginnt, gilt wie eine mit `:hold 0.25` oder `:last-frame 0.25` davor.

Zu #895, Punkt 1 und 2 ([[ADR-0176]]). Ein Schritt gilt von dem Zeitpunkt an, zu dem ein Wert kommt ([[FALLBACK-03]], [[FALLBACK-04]]). Mit `(value 0.0)` als erstem Schritt stünde die Lampe darum immer auf 0, auch in dem Tick, in dem das Programm ihr 1.0 gibt. Gemeint ist: Sie zeigt, was das Programm gibt, und geht aus, sobald nichts mehr kommt. Die Viertelsekunde ist die Frist, nach der etwas fehlt; so flackert auch ein Programm nicht, das nur zehnmal in der Sekunde etwas ausgibt.

Der Nebel läuft hier einen Tick lang, hält eine Viertelsekunde und geht aus. Kommt wieder ein Wert, gilt er sofort:

```pycon
>>> geraet = '(DmxOut buehne :universe 1 :in [(nebel Float :at 1 :fallback [(value 0.0)])])\n'
>>> islands = run_until(geraet + '(let [n (+ (prev n 0) 1)] (when (or (= n 1) (= n 60)) (output buehne.nebel 1.0)))', 60)
>>> [channels(islands, 'buehne', SECOND * ms // 1000)[0] for ms in (0, 200, 250, 900)], channels(islands, 'buehne', SHOW.time(118))[0]
([255, 255, 0, 0], 255)
```

Die Dauern dahinter zählen ab dem Ende der Viertelsekunde:

```pycon
>>> licht = '(DmxOut buehne :universe 1 :in [(notlicht Float :at 1 :fallback [(value 1.0) 2.0 (value 0.5)])])'
>>> [shown_after(licht, 'buehne.notlicht', s) for s in (0.2, 0.25, 2.2, 2.25)]
[':hold', '(value 1.0)', '(value 1.0)', '(value 0.5)']
```

An einer Wand ebenso:

```pycon
>>> def wand(kette, *zeiten, dateien=('pause.png',), modus=':show'):
...     venue = f'(Venue Foyer (Output wand :display 1 :fallback {kette}))'
...     return [shown_after(venue, 'wand', s, modus, dateien) for s in zeiten]
>>> wand('[:black]', 0.0, 0.2, 0.25), wand('[(still "pause.png") 5.0 :black]', 0.2, 1.0, 5.2, 5.25)
([':last-frame', ':last-frame', ':black'], [':last-frame', '(still "pause.png")', '(still "pause.png")', ':black'])
```

Steht das Halten schon da, gilt seine Dauer, auch eine kürzere, und in `:develop` hält eine Wand immer ([[FALLBACK-09]]):

```pycon
>>> def wand(kette, *zeiten, modus=':show'):
...     return [shown_after(f'(Venue Foyer (Output wand :display 1 :fallback {kette}))', 'wand', s, modus) for s in zeiten]
>>> wand('[:last-frame 0.125 :black]', 0.1, 0.125), wand('[:black]', 60.0, modus=':develop')
([':last-frame', ':black'], [':last-frame'])
```

## Modell

```python
def held_first(steps, word):
    """A chain that begins with another step holds what came last for a quarter of a second before it."""
    return steps if steps is None or text_of(steps[0][0]) == word else [(hidden(word), 0.25)] + steps
```
