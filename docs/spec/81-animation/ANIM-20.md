---
type: rule
id: ANIM-20
title: "Die Steigung"
status: decided
decisions:
  - "[[ADR-0105]]"
---
# ANIM-20 Die Steigung

> Die Steigung an einem gezählten Schlüssel ist (v⁺ − v⁻) / `(seconds (- t⁺ t⁻))` mit den gezählten Schlüsseln davor und danach, am ersten mit ihm selbst statt dem davor und am letzten mit ihm selbst statt dem danach.

Satz N41 ([[ADR-0105]], F8, Antwort A). Zwei Stücke an einem Anker haben dieselbe Steigung: Die Bewegung ruckt dort nicht. (0 s, 0), (1 s, 1), (2 s, 0), (3 s, 0) mit `e` = 0.1 haben die Steigungen 1, 0, −0.5 und 0; die Griffe sind 0.33333334 und 1.0, 1.0 und 0.16666667, −0.16666667 und 0.0. Am Anker bei 2 s liegen die beiden Griffe daneben gleich weit über und unter ihm:

```pycon
>>> wert = '(defrecord Wert (t Duration) (v Float))\n'
>>> fit = lambda keys, e: run_ticks(read(wert + f'(fit-anim (list {keys}) :tolerance {e})'), 1, ())[0][0]
>>> vs = lambda a: [dict(k.fields)['v'] for k in a.keys]
>>> vs(fit('(Wert :t (seconds 0) :v 0.0) (Wert :t (seconds 1) :v 1.0) (Wert :t (seconds 2) :v 0.0) (Wert :t (seconds 3) :v 0.0)', 0.1))
[0.0, 0.3333333432674408, 1.0, 1.0, 1.0, 0.1666666716337204, 0.0, -0.1666666716337204, 0.0, 0.0]
```

## Modell

```python
def slope_at(ks, k):
    """name -> per number (v⁺ − v⁻) / (seconds (- t⁺ t⁻)), with the keys before and after k, at an end with k itself."""
    before, after = ks[max(k - 1, 0)], ks[min(k + 1, len(ks) - 1)]
    span = in_seconds(time_value('-', key_time(after), key_time(before)))
    nb, na = along_numbers(before), along_numbers(after)
    return {n: tuple(f_div(f_sub(y, x), span) for x, y in zip(nb[n], na[n])) for n in na}
```
