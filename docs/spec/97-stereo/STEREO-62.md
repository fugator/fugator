---
type: rule
id: STEREO-62
title: "Wenn ein pan dazukommt oder wegfällt"
status: decided
decisions:
  - "[[ADR-0161]]"
---
# STEREO-62 Wenn ein pan dazukommt oder wegfällt

> Kommt an einer Stimme ein `pan` dazu oder fällt eines weg, gleiten ihre Faktoren von denen oder zu denen, mit denen sie ohne es klingt: ein Kanal auf beiden Seiten mal 1, zwei Kanäle jeder auf seiner.

Satz N62 aus dem Nachtrag ([[ADR-0161]]). In `(let [x (audio gong t)] (if links (pan x -1.0) x))` ist es dieselbe Stimme ([[FILE-12]]), einmal mit `pan` und einmal ohne; ohne den Satz spränge sie. Nach der Hälfte des Ticks spielt die rechte Box noch halb so laut:

```pycon
>>> str(moving((1.0,), (), (-1.0,), 400, 800)), str(moving((1.0,), (-1.0,), (), 400, 800))
('(1.0 0.5)', '(1.0 0.5)')
```

```pycon
>>> text = '''(Sound gong :file "gong.wav")
... (AudioOut boxen)
... (let [n (+ (prev n -1) 1) x (audio gong)]
...   (output boxen (if (= n 1) (pan x -1.0) x)))
... ;; @ 0 gong (Sound :duration 1.5)'''
>>> voices_played(text, 'boxen', 3)
[['gong wartet'], ['gong spielt'], ['gong spielt']]
```

Stehen zwei `pan` hintereinander, zählen die Faktoren, mit denen die Stimme am Ende klingt, gleich welches von beiden wegfällt. Hier legte das innere den Ton nach rechts und das äußere nach links:

```pycon
>>> [str(moving((1.0,), (1.0, -1.0), (1.0,), k, 800)) for k in (0, 400)]
['(1.0 0.0)', '(0.5 0.5)']
```

Ein Film mit links 0.5 und rechts 0.25 rückt nach links:

```pycon
>>> [str(moving((0.5, 0.25), (), (-1.0,), k, 800)) for k in (0, 400)]
['(0.5 0.25)', '(0.625 0.125)']
```

## Modell

```python
def without_pan(channels):
    """The factors of a sound that no pan puts anywhere: one channel on both sides, two each on its own."""
    return [(1.0, 1.0)] if channels == 1 else [(1.0, 0.0), (0.0, 1.0)]
```
