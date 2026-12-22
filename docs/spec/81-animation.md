---
type: chapter
title: "Animation"
status: draft
date: 2026-12-22
needs:
  - "[[79-poses]]"
---
# Animation

Das Kapitel bringt aus dem Paket „Gemälde und Animation“ ([[ADR-0105]]) die Animation: eine Kurve über die Zeit aus Schlüsseln, die wie die Eckpunkte einer Kurve als Anker und Griffe wechseln ([[DRAW-08]]), mit der Zeit je Stück gleichmäßig (F6), mit der Antwort auf Karte K3 („A: Halten“) vor dem ersten und nach dem letzten Schlüssel, und `fit-anim`, das aus vielen Schlüsseln, einer je Tick aus einer Live-Eingabe, eine Animation mit wenigen macht (F8). Eine Show liest eine Animation zur Zeit seit dem Cue, der sie startet; SZ-17 legt mit ihr Posen ([[79-poses]]) und eine Kamera.

Eine Animation zeigt sich wie eine Kurve ([[77-draw]]) als `anim` und die Liste ihrer Schlüssel, `anim[(Wuchs :t (Duration 0) :scale 1.0)|…]`.

```python
ANIM = 'Anim'


@dataclass(frozen=True)
class Anim:
    """An animation: its keys in their order (ANIM-05)."""
    keys: tuple

    def __str__(self):
        return 'anim' + str(Items(self.keys))


def key_time(key):
    return dict(key.fields)['t']
```

## Die Animation als Wert

![[ANIM-01]]

![[ANIM-02]]

![[ANIM-03]]

![[ANIM-04]]

![[ANIM-05]]

## Eine Animation lesen

![[ANIM-06]]

![[ANIM-07]]

![[ANIM-08]]

![[ANIM-09]]

![[ANIM-10]]

![[ANIM-11]]

![[ANIM-12]]

![[ANIM-13]]

![[ANIM-14]]

![[ANIM-15]]

## Aus Live-Eingabe fitten

`fit-anim` fittet wie `fit-curve` ([[DRAW-73]]) in Abschnitten, die sich teilen, wo ein Schlüssel zu weit vom Stück liegt; die Griffe nimmt es aber aus den Steigungen an den Schlüsseln, sodass zwei Stücke an einem Anker dieselbe Steigung haben und die Bewegung dort nicht ruckt (F8 in [[ADR-0105]]).

![[ANIM-16]]

![[ANIM-17]]

![[ANIM-18]]

![[ANIM-19]]

![[ANIM-20]]

![[ANIM-21]]

![[ANIM-22]]

![[ANIM-23]]

## Auf der GPU

![[ANIM-24]]

## Module

![[ANIM-25]]
