---
type: rule
id: SRC-15
title: "Mit :slew geht der Wert schrittweise"
status: decided
decisions:
  - "[[ADR-0090]]"
---
# SRC-15 Mit `:slew` geht der Wert schrittweise

> Mit `:slew` wird der Wert `v`, den `show` von einem Control sendet, in jedem Tick von `show` zu `(if (<= (abs (- f v)) s) f (if (< v f) (+ v s) (- v s)))`, mit dem Wert `f` seines Faders und seinem Schritt `s`.

Aus F4 ([[ADR-0090]]), als Satz N15: Der Wert rückt in jedem Tick von `show` um einen Schritt auf den Wert des Faders zu und erreicht ihn genau. `f` ist der Wert des Faders nach `:range` ([[SRC-11]]); woher `v` am Anfang kommt, sagt [[SRC-16]].

Nach unten geht es ebenso. Der Fader geht in Tick 1 von `show` von 1.0 auf 0.5; `licht` liest ab Tick 14 genau 0.5:

```pycon
>>> text = '''(Control w :default 1.0 :range [0 1] :slew 0.2)
... (defisland licht :tick 120 (control w))
... ;; @ 1 w 0.5'''
>>> v = island_values(text, 'licht', 16)
>>> v[:4], v[12:]
([1.0, 1.0, 0.9583333134651184, 0.9166666269302368], [0.5416664481163025, 0.5, 0.5, 0.5])
```

## Modell

```python
def slewed(v, f, s):
    """What show sends of a control under :slew: its last value v one step s nearer the fader f, or f once it is near."""
    if abs(apply_operator('-', [f, v])) <= s:
        return f
    return apply_operator('+', [v, s]) if v < f else apply_operator('-', [v, s])
```
