---
type: rule
id: PORT-26
title: "control liest aus show"
status: decided
decisions:
  - "[[ADR-0056]]"
---
# PORT-26 control liest aus show

> `(control c)` liest wie `(port show c)`, mit `:latest`.

Aus Z9 ([[ADR-0056]]), erster Satz, mit kern 7 Nr. 8 und E15. Vor der ersten Nachricht gilt der `:default` ([[PORT-29]]). `show` ist eine Island ([[PORT-24]]), und ihre Ausgänge sind ihre Controls und Trigger: `(port show c)` und ein Eingang `(c Typ :from show)` lesen das Control wie `(control c)`, und ein Control, das das Programm nicht deklariert, ist `E-PORT-03` ([[PORT-18]], [[PORT-19]]; Z1 in [[ADR-0090]]).

```pycon
>>> text = '''(Control helligkeit :default 0.8)
... (port show helligkeit)'''
>>> island_values(text, 'main', 4, faders={'helligkeit': {5: 0.3}})
[0.800000011920929, 0.800000011920929, 0.800000011920929, 0.30000001192092896]
```

```fuga clean value=0.0,0.5,0.25
(Control helligkeit :default 0.5)
(defisland licht :tick 60 :in [(helligkeit Float :from show)] :out [(hell Float :init 0.0)]
  (send helligkeit -> hell))
(port licht hell)
;; @ 1 helligkeit 0.25
```

Ob ein Control `:read :all` kennt, fragt [[NR-75]], auch über `port`:

```fuga open=NR-75
(Control helligkeit :default 0.5)
(count (port show helligkeit :read :all))
```

Das Beispiel des Dokuments: Ändert sich der Fader in Tick 5 von `show` (41,667 ms), liest `main` den neuen Wert in Tick 3 (50 ms):

```pycon
>>> text = '''(Control helligkeit :default 0.8)
... (control helligkeit)'''
>>> island_values(text, 'main', 4, faders={'helligkeit': {5: 0.3}})
[0.800000011920929, 0.800000011920929, 0.800000011920929, 0.30000001192092896]
```

Ohne Fader liest `main` immer den `:default`:

```fuga clean value=0.800000011920929,0.800000011920929,0.800000011920929
(Control helligkeit :default 0.8)
(control helligkeit)
```

## Modell

```python
@form('control')
def eval_control(node, env, run):
    (c,), pairs = read_parts(node, 1)
    return read_control(run.island, c.text, option(pairs, ':init'), env, run, node)


def control_names(islands):
    return [d.items[1].text for d in islands.controls]


def read_control(turn, name, init, env, run, reader):
    """What a reader reads from a control, also as (port show c) or (c Typ :from show): with :latest from show; before
    the first message its :init, else the :default of the declaration (PORT-29)."""
    declared = next(d for d in turn.islands.controls if d.items[1].text == name)
    default = option(read_parts(declared, 1)[1], ':default')
    return read_port(turn, 'show', name, None, None, lambda: start_value(init, default, env, run), reader)
```
