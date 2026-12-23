---
type: rule
id: TEXT-15
title: "So viele Argumente wie Stellen"
status: decided
decisions:
  - "[[ADR-0112]]"
diagnostic: E-AUFRUF-01
implementation: "`type_format`"
---
# TEXT-15 So viele Argumente wie Stellen

> Stehen hinter einem `muster` ohne falsche Klammer nicht so viele Argumente, wie es Stellen `{}`, `{:.n}` und `{:0n}` hat, ist das `format` `E-AUFRUF-01`.

Satz N10 in seinem Wortlaut aus Nachtrag 5, zu P3, P18 und P23 ([[ADR-0112]]). Zu wenige und zu viele sind derselbe Fehler:

```fuga finding=E-AUFRUF-01@1
(format "{} von {}" 3)
```

```fuga finding=E-AUFRUF-01@1
(format "Hallo" 3)
```

```fuga finding=E-AUFRUF-01@1
(format "{:.1}")
```

```fuga finding=E-AUFRUF-01@1
(format "{:02}")
```

```fuga clean value="08:05:2.5"
(format "{:02}:{:02}:{:.1}" 8 5 2.5)
```

Was von einem Argument zu viel sonst noch offen ist, ist kein zweiter Fehler:

```fuga finding=E-AUFRUF-01@1
(format "Hallo" (None))
```

```fuga clean value="3{}5"
(format "{}{{}}{}" 3 5)
```

Ist eine Klammer falsch, meldet der Prüfer nur das ([[TEXT-14]]):

```fuga finding=E-FORM-03@1
(format "{} von {" 3 5 7)
```

## Modell

```python
@typer('format')
def type_format(node, t):
    parts = pattern_of(node)
    if parts is None and len(node.items) > 1:
        return ANY                                       # nothing under it is read (scan_format)
    args = [type_of(a, t) for a in node.items[1:]][1:]
    places = parts[1::2] if parts else ['']              # (format) lacks the pattern (TEXT-13)
    if len(args) != len(places):
        t.report('E-AUFRUF-01', node.line, f'format mit {len(places)} Stellen und {len(args)} Argumenten')
        t.give_up(*args)
    for a, how in zip(args, places):
        if how:
            t.expect(FLOAT if how[0] == '.' else INT, a, node.line, 'ein Argument von format')
        else:
            with_text('format', a, node, t)
    return STRING
```
