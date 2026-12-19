---
type: rule
id: SRC-14
title: "Der Schritt von :slew"
status: decided
decisions:
  - "[[ADR-0090]]"
---
# SRC-14 Der Schritt von `:slew`

> Mit `:slew t` ist der Schritt eines Controls `(/ (- hi lo) (* t r))`, mit den Grenzen `lo` und `hi` seines `:range` und dem Takt `r` von `show` in Hz.

Aus F4, Antwort A ([[ADR-0090]], Karte K3), als Satz N14: Der ganze Bereich dauert `t` Sekunden. `r` ist im Modell 120 ([[PORT-27]]), als `Float`. Die Seite SZ-16 sagt bei 0:30: „die Striche zittern, gleitend über 0,2 s“.

Das Beispiel von F4: Der Schritt ist `(/ (- 1.0 0.0) (* 0.2 120.0))`, 0.0416666679084301. Der Fader geht in Tick 1 von `show` auf 1.0; `licht` liest den Wert eines Ticks `k` von `show` in seinem Tick `k + 1` ([[ISLAND-03]]) und erreicht 1.0 in Tick 25, nach 0,2 s:

```pycon
>>> text = '''(Control wackeln :default 0.0 :range [0 1] :slew 0.2)
... (defisland licht :tick 120 (control wackeln))
... ;; @ 1 wackeln 1.0'''
>>> v = island_values(text, 'licht', 27)
>>> v[:4], v[24:]
([0.0, 0.0, 0.0416666679084301, 0.0833333358168602], [0.9583334922790527, 1.0, 1.0])
```

Der halbe Weg dauert die halbe Zeit: Ab Tick 14 liest `licht` 0.5.

```pycon
>>> text = '''(Control wackeln :default 0.0 :range [0 1] :slew 0.2)
... (defisland licht :tick 120 (control wackeln))
... ;; @ 1 wackeln 0.5'''
>>> v = island_values(text, 'licht', 16)
>>> v[12:]
[0.458333283662796, 0.4999999403953552, 0.5, 0.5]
```

`main` liest mit 60 Hz jeden zweiten Wert:

```fuga clean value=0.0,0.0416666679084301,0.125,0.2083333432674408
(Control wackeln :default 0.0 :range [0 1] :slew 0.2)
(control wackeln)
;; @ 1 wackeln 1.0
```

## Modell

```python
def step_of(lo, hi, t):
    """The step of a control under :slew t and :range [lo hi]: the whole range in t seconds of show."""
    return apply_operator('/', [apply_operator('-', [hi, lo]), apply_operator('*', [t, float(SHOW.rate)])])
```
