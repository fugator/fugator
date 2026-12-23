---
type: rule
id: TIME-44
title: "format-time"
status: decided
decisions:
  - "[[ADR-0133]]"
---
# TIME-44 format-time

> `(format-time x muster)` ist `muster`, in dem die Buchstaben der Tabelle unten durch die Teile von `x` ersetzt sind.

Satz N117 zu P4 ([[ADR-0133]]). Die Tabelle steht in [[74-time]].

```fuga clean value="24.12.2026"
(format-time 2026-12-24 "d.M.yyyy")
```

```fuga clean value=true
(= (format-time wall-clock "d.M.yyyy, HH:mm") "22.12.2026, 19:47")
;; @ 0 wall-clock 2026-12-22T19:47:21+01:00
```

```fuga clean value=true
(= (format-time 2027-01-03 "dd.MM.yyyy d.M.") "03.01.2027 3.1.")
```

```fuga clean value=true
(= (format-time 08:05:09 "HH-mm-ss H") "08-05-09 8")
```

So heißt ein Foto nach seiner Sekunde (P17):

```fuga clean value=true
(= (format "foto-{}.png" (format-time wall-clock "yyyy-MM-dd_HH-mm-ss")) "foto-2026-12-22_19-47-21.png")
;; @ 0 wall-clock 2026-12-22T19:47:21+01:00
```

```fuga finding=E-TYP-09@1
(format-time 18 "HH")
```

```fuga finding=E-AUFRUF-01@1
(format-time 18:30)
```

## Modell

```python
def time_parts(value, run):
    """The parts of a time as numbers, by the letter that stands for them in a pattern."""
    day, clock = local(value, zone_of(run)) if isinstance(value, WallTime) else (value, value)
    out = dict(zip('yMd', civil(day.days))) if isinstance(day, Date) else {}
    return {**out, **(dict(zip('Hms', parts_of_clock(clock))) if isinstance(clock, TimeOfDay) else {})}


WORDS_FOR = {'EEEE': {'de': ('Montag', 'Dienstag', 'Mittwoch', 'Donnerstag', 'Freitag', 'Samstag', 'Sonntag'), 'en': WEEKDAYS},
             'MMMM': {'de': ('Januar', 'Februar', 'März', 'April', 'Mai', 'Juni', 'Juli', 'August', 'September', 'Oktober', 'November', 'Dezember'),
                      'en': ('January', 'February', 'March', 'April', 'May', 'June', 'July', 'August', 'September', 'October', 'November', 'December')}}
OF_A_DAY, OF_A_CLOCK = ('yyyy', 'MM', 'M', 'dd', 'd', 'EEEE', 'MMMM'), ('HH', 'H', 'mm', 'ss')
OF_TIMES = {'WallTime': OF_A_DAY + OF_A_CLOCK, 'Date': OF_A_DAY, 'TimeOfDay': OF_A_CLOCK}    # what a pattern may ask of each


def time_pattern(text):
    """The pattern read from the left: (what stands there, whether it stands for itself); of a letter, as many as stand
    in a row; what stands between two ' stands for itself."""
    parts, i = [], 0
    while i < len(text):
        end = text.find("'", i + 1) if text[i] == "'" else -1
        if end > 0:
            parts.append((text[i + 1:end], True))
            i = end + 1
            continue
        n = 1
        while text[i].isalpha() and text[i:i + n + 1] == text[i] * (n + 1):
            n += 1
        parts.append((text[i:i + n], not text[i].isalpha()))
        i += n
    return parts


@form('format-time')
def eval_format_time(node, env, run):
    (x, pattern), options = call_parts(node)
    value = evaluate(x, env, run)
    numbers, out = time_parts(value, run), ''
    for part, itself in time_pattern(string_of(pattern.text)):
        if itself:
            out += part
        elif part in WORDS_FOR:
            day = local(value, zone_of(run))[0] if isinstance(value, WallTime) else value
            words = WORDS_FOR[part][string_of(options[':lang'].text)]
            out += words[(day.days + 3) % 7 if part == 'EEEE' else civil(day.days)[1] - 1]
        else:
            out += f'{numbers[part[0]]:0{len(part)}d}'
    return out
```
