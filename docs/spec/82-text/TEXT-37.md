---
type: rule
id: TEXT-37
title: "Führende Nullen"
status: decided
decisions:
  - "[[ADR-0112]]"
---
# TEXT-37 Führende Nullen

> Ein `{:0n}` in `muster`, mit einer Ziffer `n` von 1 bis 9, wird durch das nächste Argument ersetzt, ein `Int`, mit so vielen Nullen vor seinen Ziffern, dass es wenigstens `n` sind.

Satz N94 aus Nachtrag 5, zu P23 ([[ADR-0112]]), geschrieben wie in Rust und Python.

```fuga clean value="09:05"
(format "{:02}:{:02}" 9 5)
```

```fuga clean value="007"
(format "{:03}" 7)
```

Abgeschnitten wird nichts:

```fuga clean value="123"
(format "{:02}" 123)
```

```fuga clean value="00"
(format "{:02}" 0)
```

Gezählt werden die Ziffern, nicht das Minus davor:

```fuga clean value="-05"
(format "{:02}" -5)
```

Eine laufende Zeit in Minuten und Sekunden:

```fuga clean value="02:05"
(let [s (floor-int 125.4)] (format "{:02}:{:02}" (/ s 60) (mod s 60)))
```

Eine `Float` nimmt die Stelle nicht, und einen Text auch nicht:

```fuga finding=E-TYP-09@1
(format "{:02}" 9.5)
```

```fuga finding=E-TYP-09@1
(format "{:02}" "9")
```

## Modell

```python
def padded(x, digits):
    """The Int x with zeros in front of its digits, so that there are at least so many."""
    return ('-' if x < 0 else '') + str(abs(x)).rjust(digits, '0')
```
