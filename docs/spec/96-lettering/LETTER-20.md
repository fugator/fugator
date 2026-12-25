---
type: rule
id: LETTER-20
title: "Der Abstand der Zeilen"
status: decided
decisions:
  - "[[ADR-0161]]"
---
# LETTER-20 Der Abstand der Zeilen

> Mit `:line k` steht die nächste Zeile `k`-mal so weit unter ihr.

Satz N20 zu P4 ([[ADR-0161]]). Mit 2.0 liegt zwischen zwei Zeilen eine leere, und unter der letzten nichts:

```pycon
>>> first_value(r'(extent (layout "a\nb" :size 0.5 :line 2.0))')
'(0.5 1.5)'
```

```fuga clean value=Satz[1.0|a@-0.5/0.5|b@-0.5/-1.5]
(layout "a\nb" :size 1.0 :line 2.0)
```

Mit 0.0 stehen alle übereinander, und die Höhe ist die einer Zeile:

```fuga clean value=Satz[1.0|a@-0.5/-0.5|b@-0.5/-0.5]
(layout "a\nb" :size 1.0 :line 0.0)
```

## Modell

```python
def line_step(size, k):
    """How far the next line stands below one, exactly: as the font says, one size in the test font, times k."""
    return whole(size) * whole(no_less(k)) // ONE
```
