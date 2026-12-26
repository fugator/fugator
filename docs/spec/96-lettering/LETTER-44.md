---
type: rule
id: LETTER-44
title: "Das Feld hinter der Zeile"
status: decided
decisions:
  - "[[ADR-0161]]"
---
# LETTER-44 Das Feld hinter der Zeile

> Hinter dem Text von `hud` liegt ein Feld in Schwarz mit der Deckkraft 0.5, auf jeder Seite 0.02 größer als er.

Satz N44 zu P8 ([[ADR-0161]]). Die Zeile steht auf jedem Bild lesbar. Zwischen zwei Reihen von Probepunkten liegen hier 0.0125; das Feld reicht 0.02 über das Zeichen hinaus, das sind auf jeder Seite zwei Reihen. Wo es allein liegt, bleibt vom Blau die Hälfte:

```pycon
>>> zeilen = picture('(hud (generate (rel 1.0) (fn [p] (rgb 0.0 0.0 1.0))) "a")', 40, 40, 'b')[6:-1].split('|')
>>> [zeile.split(';')[:4] for zeile in zeilen[:3]]
[['0.875', '0.75', '0.875', '1.0'], ['0.75', '1.0', '0.75', '1.0'], ['0.875', '0.75', '0.875', '1.0']]
```

Hinter einem leeren Text ist es 0.04 breit ([[LETTER-26]]):

```pycon
>>> zeilen = picture('(hud (generate (rel 1.0) (fn [p] (rgb 0.0 0.0 1.0))) "")', 40, 40, 'b')[6:-1].split('|')
>>> [zeile.split(';')[:4] for zeile in zeilen[:3]]
[['0.875', '0.875', '1.0', '1.0'], ['0.75', '0.75', '1.0', '1.0'], ['0.875', '0.875', '1.0', '1.0']]
```

Auf 1920 × 1080 geht das Feld hinter `(hud b "ab")` in x von −1.7478 bis −1.6078 und in y von 0.88 bis 0.97; der Text beginnt bei x = −1.7278 und y = 0.95 und ist 0.1 breit und 0.05 hoch:

```pycon
>>> around((single(0.1), single(0.05)))
(-0.019999999552965164, -0.07000000029802322, 0.12000000476837158, 0.019999999552965164)
```

## Modell

```python
def around(extent):
    """The box of a field that is 0.02 larger on each side than a text of this extent that begins at the zero point and
    goes to the right and down."""
    more = single(0.02)
    return -more, -f_add(extent[1], more), f_add(extent[0], more), more
```
