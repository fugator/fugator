---
type: rule
id: LAG-23
title: "59,94 ist 60"
status: decided
decisions:
  - "[[ADR-0181]]"
---
# LAG-23 59,94 ist 60

> Weicht die Bildrate des Bildschirms um höchstens ein Hundertstel ihrer selbst von einem ganzen Vielfachen des Bildtakts ab, gehört jeder Tick von `main` zu einem seiner Bilder, und der Bildtakt ist die Bildrate geteilt durch das Vielfache.

Satz B3 ([[ADR-0181]]). Er gilt neben `:rate`, denn ohne die Angabe ist der Bildtakt schon der des Schirms ([[LAG-21]]). Kaum ein Schirm zeigt genau 60 Bilder; üblich sind 59,94. Ohne den Satz fiele mit `:rate 60` alle siebzehn Sekunden ein Bild weg, sichtbar als kleiner Ruck.

| Schirm | mit `:rate 60` rechnet `main` |
| --- | --- |
| 59,94 Hz | für jedes Bild, 59,94-mal |
| 119,88 Hz | für jedes zweite, 59,94-mal |
| 240 Hz | für jedes vierte, 60-mal |
| 144 Hz | 60-mal; jedes Bild steht zwei oder drei Bilder des Schirms lang |
| 50 Hz | 60-mal; jedes sechste Bild sieht niemand |

`picture_rate` gibt die Bilder in der Sekunde als Bruch, und beide Seiten gehen als Bruch hinein:

```pycon
>>> [picture_rate((60, 1), screen) for screen in ((5994, 100), (11988, 100), (240, 1), (144, 1), (50, 1))]
[(2997, 50), (2997, 50), (60, 1), (60, 1), (60, 1)]
>>> picture_rate((30, 1), (5994, 100)), picture_rate((60, 1), None), picture_rate(None, (5994, 100))
((2997, 100), (60, 1), (2997, 50))
```

Genau ein Hundertstel zählt noch dazu. Passen zwei Vielfache, gilt das nähere, bei gleichem Abstand das kleinere:

```pycon
>>> picture_rate((99, 1), (100, 1)), picture_rate((98, 1), (100, 1)), picture_rate((101, 1), (100, 1))
((100, 1), (98, 1), (100, 1))
>>> picture_rate((2, 1), (101, 1)), picture_rate((2, 1), (103, 1)), picture_rate((3, 1), (299, 1)), picture_rate((1000, 1), (60, 1))
((101, 50), (103, 51), (299, 100), (1000, 1))
```

Im Lauf, als Hundertstel gezeigt:

```fuga clean value=5994,5994,5994
(Venue Foyer (Output wand :display 1 :rate 60))
(output wand (generate (pixels 1 1) (fn [p] (rgb 0.0 0.0 0.0))))
(round-int (* 100.0 tick-rate))
;; @ 0 wand :shows 119.88
```

## Modell

```python
def picture_rate(written, screen):
    """How many ticks a second the display clock has: what stands behind :rate, or what the screen shows, or 60, each as
    (numerator, denominator); None where nothing is written and where no screen shows a picture."""
    if written is None or screen is None:
        num, den = written or screen or (DISPLAY.rate, DISPLAY.step)
    else:
        pictures, ticks = screen[0] * written[1], written[0] * screen[1]     # over one denominator
        times = -((ticks - 2 * pictures) // (2 * ticks))                     # the nearest, of two the smaller one
        num, den = (screen[0], screen[1] * times) if times and 100 * abs(pictures - times * ticks) <= pictures else written
    return num // math.gcd(num, den), den // math.gcd(num, den)
```
