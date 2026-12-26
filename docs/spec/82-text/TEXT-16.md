---
type: rule
id: TEXT-16
title: "Die Zahl der Stellen"
status: decided
decisions:
  - "[[ADR-0112]]"
---
# TEXT-16 Die Zahl der Stellen

> Ein `{:.n}` in `muster`, mit einer Ziffer `n`, wird durch das nächste Argument ersetzt, eine `Float`, gerundet auf `n` Stellen hinter dem Punkt.

Satz N76 zu P18 ([[ADR-0112]]), wie in Rust.

```pycon
>>> run_program(read('(format "{:.1} s" 12.283334)'), 1)
['12.3 s']
>>> run_program(read('(format "{}: {:.1} m" "Julia" 1.25)'), 1)
['Julia: 1.2 m']
```

```fuga clean value="0.50"
(format "{:.2}" 0.5)
```

```fuga clean value="100.0"
(format "{:.1}" 99.96)
```

Ein Literal ohne Punkt ist dort eine `Float` ([[NUM-08]]); ein `Int` ist keine:

```fuga clean value="3.0"
(format "{:.1}" 3)
```

```fuga finding=E-TYP-09@1
(let [n (count [1 2])] (format "{:.1}" n))
```

```fuga finding=E-TYP-09@1
(format "{:.1}" "a")
```

```fuga clean value="-1.50"
(format "{:.2}" -1.5)
```

## Modell

```python
def fixed(x, places):
    """The Float x rounded to so many places behind the point."""
    if not math.isfinite(x):
        return text_of_float(x)                          # TEXT-20
    d = rounded_to(x, places)
    s = str(d).rjust(places + 1, '0')
    text = s[:-places] + '.' + s[-places:] if places else s
    return ('-' if x < 0 and d else '') + text           # no minus at a rounded zero (TEXT-19), no point at {:.0} (TEXT-18)
```
