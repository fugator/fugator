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

Ein Control kennt `:read :all` nicht, auch über `port` und über einen Eingang nicht ([[PORT-41]]); das meldet die Signatur, und dort hält das Modell an:

```fuga open=signatures
(Control helligkeit :default 0.5)
(count (port show helligkeit :read :all))
```

```fuga open=signatures
(Control helligkeit :default 0.5)
(defisland licht :tick 60 :in [(helligkeit Float :from show :read :all)] (count helligkeit))
```

Das Beispiel des Dokuments: Ändert sich der Fader in Tick 5 von `show` (41,667 ms), liest `main` den neuen Wert in Tick 3 (50 ms):

```pycon
>>> text = '''(Control helligkeit :default 0.8)
... (control helligkeit)'''
>>> island_values(text, 'main', 4, faders={'helligkeit': {5: 0.3}})
[0.800000011920929, 0.800000011920929, 0.800000011920929, 0.30000001192092896]
```

Vor der ersten Nachricht hat der Wert, den ein Leser liest, den Typ des `:default`, wie ein Startwert an einem Port einer Island den des Ports ([[SRC-25]], [[PORT-43]]). Kommt das `:init` von `main`, dessen Typ der Prüfer nicht kennt ([[PORT-17]]), und hat es im Lauf einen anderen, hält das Modell am Kasten `signatures` an:

```fuga clean open=signatures
(Control helligkeit :default 0.5)
(send 1 -> p)
(control helligkeit :init (port main p :init 1))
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
    the first message its :init, else the :default of the declaration (PORT-29), as show computes it."""
    declared = next(d for d in turn.islands.controls if d.items[1].text == name)
    default = option(read_parts(declared, 1)[1], ':default')
    return read_port(turn, 'show', name, None, None, lambda: control_start(turn, name, init, default, env, run), reader)


def control_start(turn, name, init, default, env, run):
    """The start value of a reader of a control: of the kind of the :default, like a start value at a port of an
    island (PORT-17)."""
    start = None if default is None else once(turn.islands, default, turn)
    value = start if init is None else evaluate(init, env, run)
    if start is not None and not of_control(turn.islands, default, value, start):
        not_modelled('signatures', f'Startwert: {show_value(value)} am Control {name} mit dem :default {show_value(start)}')
    return value


def of_control(islands, default, value, start):
    """Has the value the type of the control, that of its :default (SRC-25)? Where the model does not know the values
    of the type (PORT-17), it compares their kinds."""
    known = holds(value, read(types_of(islands.trees)[default.path])[0], program_types(islands.trees))
    return type(value) is type(start) if known is None else known


def once(islands, node, turn):
    """An expression of a declaration, which reads nothing (PORT-37): computed once in a run, with the types of the
    program (TYPE-01)."""
    if node.path not in islands.held:
        islands.held[node.path] = evaluate(node, defined_env(islands.trees), Run({}, {}, types=types_of(islands.trees), island=turn))
    return islands.held[node.path]
```
