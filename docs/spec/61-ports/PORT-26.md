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

Aus Z9 ([[ADR-0056]]), erster Satz, mit kern 7 Nr. 8 und E15. Vor der ersten Nachricht gilt der `:default` ([[PORT-29]]). `(port show c)` selbst schreibt kein Beispiel: `show` ist keine Island des Programms, und das Modell hält daran am Kasten `sources` ([[PORT-18]]).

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
    declared = next(d for d in run.island.islands.controls if d.items[1].text == c.text)
    default = option(read_parts(declared, 1)[1], ':default')
    return read_port(run.island, 'show', c.text, None, None, lambda: start_value(option(pairs, ':init'), default, env, run), node)
```
