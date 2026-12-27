---
type: rule
id: FALLBACK-03
title: "Wie lange ein Schritt gilt"
status: decided
decisions:
  - "[[ADR-0125]]"
---
# FALLBACK-03 Wie lange ein Schritt gilt

> Hinter einem Schritt darf seine Dauer in Sekunden stehen, eine Zahl über 0; ohne sie gilt er ohne Ende.

Satz S14c zu P14 ([[ADR-0125]]). Der letzte Schritt gilt ohne Ende, auch wenn hinter ihm eine Dauer steht; so sagt es `ne-abschluss.md` 6.3 Punkt 3. Hier steht je Zeile, was eine Wand 1 s, 10 s und 60 s nach dem letzten Bild zeigt:

```pycon
>>> def wand(kette, dateien=('pause.png',), modus=':show'):
...     venue = f'(Venue Foyer (Output wand :display 1 {kette}))'
...     return [shown_after(venue, 'wand', s, modus, dateien) for s in (1.0, 10.0, 60.0)]
>>> wand(':fallback [:last-frame 2.0 (still "pause.png")]')
[':last-frame', '(still "pause.png")', '(still "pause.png")']
>>> wand(':fallback [:last-frame 2.0 (still "pause.png") 30.0 :black]')
[':last-frame', '(still "pause.png")', ':black']
>>> wand(':fallback [:last-frame 2 (still "pause.png") 5]'), wand(':fallback [:last-frame :black]')
([':last-frame', '(still "pause.png")', '(still "pause.png")'], [':last-frame', ':last-frame', ':last-frame'])
```

Eine Dauer gilt bis zu ihrem Ende; genau nach 2 s kommt der nächste Schritt:

```pycon
>>> licht = '(DmxOut buehne :universe 1 :in [(nebel Float :at 40 :fallback [:hold 2.0 (value 0.0)])])'
>>> [shown_after(licht, 'buehne.nebel', s) for s in (1.9, 2.0)]
[':hold', '(value 0.0)']
```

## Modell

Welcher Schritt gilt, rechnet eine Funktion aus der Kette, den Sekunden seit dem letzten Bild oder Wert und den Dateien, die sich zeigen lassen.

```python
def step_now(steps, seconds, files):
    """The step of a chain that holds so long after the last picture or value; the last one holds without end. A still that
    cannot be shown gives its place to the next step, and black stands behind the last (FALLBACK-06)."""
    for k, (step, lasts) in enumerate(steps):
        last = k == len(steps) - 1
        if is_form(step, 'still') and string_of(step.items[1].text) not in files:
            if last:
                return hidden(':black')
        elif last or lasts is None or seconds < lasts:
            return step
        else:
            seconds -= lasts


def shown_after(text, target, seconds, mode=':show', files=()):
    """What an output for a picture or a lamp of this program does so long after the last picture or value it got."""
    return text_of(step_now(chain_in(mode, island_heads(read(text)).sinks[target]), seconds, files))
```
