---
type: rule
id: ANIM-22
title: "Der Abstand zweier Schlüssel"
status: decided
decisions:
  - "[[ADR-0105]]"
---
# ANIM-22 Der Abstand zweier Schlüssel

> Der Abstand zweier Schlüssel ist die Wurzel aus der Summe der Quadrate der Unterschiede aller Zahlen ihrer Felder aus `Float`, Vektoren und `Color`, in der Folge der Felder und Komponenten, jeder Schritt einzeln gerundet.

Satz N43 ([[ADR-0105]], P16). Alle Zahlen zusammen: Mischt ein Schlüssel Einheiten, etwa Meter und Bogenmaß, gilt `e` für beide; ein Programm, das das nicht will, fittet zwei Animationen. Hier liegt der Schlüssel bei 1 s in `v` 0.3 und in `w` 0.4 neben dem Stück, zusammen 0.5: Mit `e` = 0.45 teilt er, mit 0.55 nicht:

```pycon
>>> zwei = '(defrecord Zwei (t Duration) (v Float) (w Float))\n(fit-anim (list (Zwei :t (seconds 0) :v 0.0 :w 0.0) (Zwei :t (seconds 1) :v 0.6 :w 0.8) (Zwei :t (seconds 2) :v 0.0 :w 0.0)) :tolerance {})'
>>> [len(run_ticks(read(zwei.format(e)), 1, ())[0][0].keys) for e in ('0.45', '0.55')]
[7, 4]
```

## Modell

```python
def key_distance(p, q):
    s, np_, nq = 0.0, along_numbers(p), along_numbers(q)
    for n in np_:
        for x, y in zip(np_[n], nq[n]):
            g = f_sub(x, y)
            s = f_add(s, f_mul(g, g))
    return f_root(s)
```
