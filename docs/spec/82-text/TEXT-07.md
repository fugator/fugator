---
type: rule
id: TEXT-07
title: "Was einen Text hat"
status: decided
decisions:
  - "[[ADR-0112]]"
  - "[[ADR-0133]]"
diagnostic: E-TYP-09
implementation: "`with_text` fragt, `type_str` in [[TEXT-06]] und `type_format` in [[TEXT-15]] rufen es"
---
# TEXT-07 Was einen Text hat

> Einen Text haben `String`, `Int`, `Float`, `Bool`, `Keyword`, `WallTime`, `Date`, `TimeOfDay` und Enums, deren Fälle keinen Payload tragen; ein anderes Argument von `str` und `format` ist `E-TYP-09`.

Satz N11 zu P2 ([[ADR-0112]]), mit den drei Typen für Uhrzeit und Datum aus P4 ([[ADR-0133]]). Wie die Texte aussehen, sagen [[TEXT-08]] bis [[TEXT-11]] und [[TIME-43]].

```fuga clean value="3"
(str 3)
```

Ein Vektor, eine Farbe, eine Liste, eine `Option` und ein Record haben keinen:

```fuga finding=E-TYP-09@1
(str (vec2 1.0 2.0))
```

```fuga finding=E-TYP-09@1
(str [1 2])
```

```fuga finding=E-TYP-09@1
(str (list))
```

```fuga finding=E-TYP-09@1
(format "{}" (parse-int "1"))
```

Ein Enum, von dem ein Fall einen Payload trägt, hat auch an den anderen Fällen keinen Text:

```fuga finding=E-TYP-09@2
(defenum Akt (Intro) (Finale (n Int)))
(str (Intro))
```

Eine Uhrzeit, ein Tag und ein Zeitpunkt haben einen:

```fuga clean value=true
(= (str 2026-12-24) "2026-12-24")
```

Eine Zeit der Show und eine Spanne schreibt man als Zahl, `(str (seconds now))`:

```fuga finding=E-TYP-09@1
(str (seconds 1.0))
```

Eine Typvariable hat keinen, denn kein Interface verspricht ihn:

```fuga finding=E-TYP-09@1
(defop zeig [(x t)] -> String (str x))
(zeig 1)
```

## Modell

```python
def has_text(typ, t):
    return typ in (STRING, INT, FLOAT, BOOL, KEYWORD, WALL_TIME, DATE, TIME_OF_DAY, ANY) or is_enum(typ, t) and not enum_payloads(typ, t)


def with_text(head, a, item, t):
    """This argument of head must have a text; the text of a WallTime depends on the time zone (TIME-43)."""
    def check():
        if not has_text(seen(a, t), t):
            t.report('E-TYP-09', t.origin(item).line, f'{head} mit {show_type(seen(a, t))}')
            t.give_up(a)                                  # TYPE-20
        elif seen(a, t) == WALL_TIME:
            zone_read(item, t)
    t.known(a, check)
```
