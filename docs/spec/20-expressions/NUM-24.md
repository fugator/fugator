---
type: rule
id: NUM-24
title: "Die Bits von NaN"
status: decided
decisions:
  - "[[ADR-0162]]"
---
# NUM-24 Die Bits von NaN

> Wo die Bits einer `Float` zählen, hat jedes NaN dieselben, 0x7FC00000.

Satz N19 zu P1 ([[ADR-0162]]). IEEE 754 kennt viele Bitmuster für NaN, und welches herauskommt, ist von Prozessor zu Prozessor verschieden. Die Bits zählen bei `changed?` ([[STATE-06]]), bei allem, was nur bei einer Änderung rechnet ([[INCR-10]]), und bei `hash` ([[RAND-06]]). Hier sind beide NaN verschieden gerechnet, und nichts ändert sich:

```fuga clean value=false,false,false,false
(let [t (+ (prev t 0) 1)
      null 0.0]
  (changed? (if (< t 3) (/ null null) (- 0.0 (* null (/ 1.0 null))))))
```

```fuga clean value=true
(let [null 0.0] (= (hash (/ null null)) (hash (- 0.0 (/ null null)))))
```

```pycon
>>> import math
>>> hex(float_bits(-math.nan)), hex(float_bits(1.0))
('0x7fc00000', '0x3f800000')
```

Im Modell ist jedes gerechnete NaN sogar dasselbe Ding, denn Python hält zwei NaN sonst für verschieden, und zwei gleiche Läufe wären es dann auch:

```pycon
>>> run_program(read('(/ 0.0 0.0)'), 2) == run_program(read('(- 0.0 (/ 0.0 0.0))'), 2)
True
>>> run_program(read('(abs (- (/ 0.0 0.0)))'), 2) == run_program(read('(/ 0.0 0.0)'), 2)
True
>>> bild = '(generate (rel 1.0) (fn [p] (rgb (/ 0.0 0.0) 1.0 1.0)))'
>>> run_ticks(read(bild), 2, (2, 1)) == run_ticks(read(bild), 2, (2, 1))
True
```

## Modell

```python
import struct

NAN_BITS = 0x7FC00000


def float_bits(x):
    """The 32 bits of a Float, where they count; every NaN has the same."""
    return NAN_BITS if is_nan(x) else struct.unpack('<I', struct.pack('<f', x))[0]
```
