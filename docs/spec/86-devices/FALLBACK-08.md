---
type: rule
id: FALLBACK-08
title: "Wenn wieder ein Bild kommt"
status: decided
decisions:
  - "[[ADR-0125]]"
  - "[[ADR-0176]]"
implementation: "`blends_back` sagt, wie lange; das Blenden selbst ist Sache des Hosts"
---
# FALLBACK-08 Wenn wieder ein Bild kommt

> Kommt nach mindestens einer Viertelsekunde ohne Bild wieder eines, blendet der `Output` zurück, so lange, wie er ohne Bild war, höchstens eine halbe Sekunde; nach kürzerer Zeit steht es sofort ganz da.

Satz S14h zu P14 ([[ADR-0125]]); „Kommt wieder ein Bild, blendet der Ausgang zurück (W9), kein harter Schnitt“, sagt `ne-abschluss.md` 6.3 Punkt 4. Eine feste halbe Sekunde legte nach jedem Fehler von einem Tick das alte Bild über das laufende. Die Viertelsekunde ist Antwort A der Karte 3, „Nein, erst nach einer Viertelsekunde“ ([[ADR-0176]], zu #895, Punkt 3): Schafft ein Programm nur zehn Bilder in der Sekunde, blendete die Wand sonst von jedem ins nächste, und jede Bewegung bekäme einen Schatten.

```pycon
>>> [blends_back(ohne) for ohne in (1 / 60, 0.1, 0.2, 0.25, 0.4, 0.5, 10.0)]
[0.0, 0.0, 0.0, 0.25, 0.4, 0.5, 0.5]
```

```fuga finding=W-HINWEIS-30@2 effects=1x1[1.0]->main,1x1[1.0]->main,-,1x1[1.0]->main size=1x1
(let [n (+ (prev n 0) 1)]
  (output main (generate (rel (if (= n 3) (raise "kaputt") 1.0)) (fn [p] 1.0))))
```

Hier fehlt das Bild von Tick 2, also für 1/60 s; das nächste steht sofort ganz da. Fehlt es zehn Sekunden, blendet der Ausgang eine halbe zurück.

## Modell

```python
def blends_back(seconds):
    """How long an Output blends to the new picture after so many seconds without one."""
    return min(seconds, 0.5) if seconds >= 0.25 else 0.0
```
