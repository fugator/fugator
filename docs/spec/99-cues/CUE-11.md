---
type: rule
id: CUE-11
title: "Ein Wert außerhalb des Bereichs"
status: decided
decisions:
  - "[[ADR-0170]]"
diagnostic: E-QUELLE-01
---
# CUE-11 Ein Wert außerhalb des Bereichs

> Liegt ein Wert dort außerhalb des `:range` seines Controls, meldet der Prüfer `E-QUELLE-01`.

Satz N11 zu P5 ([[ADR-0170]]). Wie ein `:default` ([[SRC-12]]). Die Grenzen selbst gehen, und ohne `:range` geht jeder Wert:

```fuga finding=E-QUELLE-01@4,E-QUELLE-01@5
(Control w :default 0.0 :range [0 1])
(Control frei :default 0.0)
(Presets Looks
  (Preset a {w 1.5})
  (Preset b {w (- 0.25 0.5)})
  (Preset c {w 1})
  (Preset d {w 0.0 frei 7.0}))
```

```fuga finding=E-QUELLE-01@2
(Control n :default 1 :range [0 4])
(Cues M (Cue 1 :set {n 5}))
```

Ob ein Wert passt, hängt nicht davon ab, was sonst im Programm falsch ist ([[FIND-02]]); einer mit einem eigenen Fehler hat nur den:

```fuga finding=E-TYP-09@1,E-QUELLE-01@3,E-TYP-09@3
(+ 1 true)
(Control w :default 0.0 :range [0 1])
(Cues M (Cue 1 :set {w 1.5}) (Cue 2 :set {w true}))
```

Beide Grenzen und eine Zahl ohne Punkt:

```fuga clean
(Control w :default 0.5 :range [0 1])
(Presets Looks (Preset zu {w 0.0}) (Preset auf {w 1}))
```

Zu einem Control ohne `:default` sagt das Modell schon nicht, was sein `:range` bedeutet ([[72-sources]]), also auch hier nichts:

```fuga clean open=library
(Control n :range [0 4])
(Cues M (Cue 1 :set {n 5}))
```

## Modell

```python
@rule('CUE-11')
def value_out_of_range(facts):
    for c, value in pairs_in(facts.top):
        found = [n for n in facts.notes.get('controls', []) if n.items[1].text == c.text]
        value_at, lo, hi = computed_beside(found[0], value, facts) if len(found) == 1 else (None, None, None)
        if lo is not None and not lo <= value_at <= hi:
            yield Finding('E-QUELLE-01', value.line, f'{show_value(value_at)} für {c.text} liegt nicht in :range [{show_value(lo)} {show_value(hi)}]')


def computed_beside(control, value, facts):
    """(the value, the bounds) where the control has :range, all with the type of its :default; None for each where the
    checker does not compute them (computed_options in 72-sources)."""
    default, bounds = (option(read_parts(control, 1)[1], word) for word in (':default', ':range'))
    if default is None or bounds is None:
        return None, None, None
    line, word = value.line, lambda text: Atom(text, value.line)
    either = Seq('(', (word('if'), word('true'), value, default), line)
    beside = Seq('(', (word('Control'), control.items[1], word(':default'), either, word(':range'), bounds), line)
    return (computed_options(beside, facts) or (None, None, None))[:3]
```
