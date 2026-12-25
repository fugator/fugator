---
type: rule
id: PORT-30
title: "Ein Control ohne :default"
status: decided
decisions:
  - "[[ADR-0056]]"
diagnostic: E-PORT-02
---
# PORT-30 Ein Control ohne :default

> Hat ein Control keinen `:default`, gilt vor der ersten Nachricht aus `show` dasselbe wie an einem Wert-Port.

Aus F6, Folge 2 ([[ADR-0056]]), als Satz N15: Ohne `:init` am Leser ist es `E-PORT-02` ([[PORT-07]]). Ob `:default` Pflicht ist, entscheidet NK. Mit `:init` am Leser ist es gültig. Für ein Control ohne `:default` sendet `show` nichts, bis sein Fader einen Wert hat ([[SRC-09]]); ohne Drehbuch liest der Leser also sein `:init`.

```fuga finding=E-PORT-02@2
(Control c)
(control c)
```

```fuga clean value=0.5,0.5,0.5
(Control c)
(control c :init 0.5)
```

```pycon
>>> island_values('''(Control c)
... (control c :init 0.5)''', 'main', 3, faders={'c': {0: 0.3}})
[0.5, 0.30000001192092896, 0.30000001192092896]
```

## Modell

```python
def unstarted_controls(facts):
    """(the name, the line) for each (control c) without an :init of a Control without a :default."""
    defaults = {c.items[1].text: option(read_parts(c, 1)[1], ':default') for c in reversed(facts.notes.get('controls', []))}
    for node in facts.notes.get('control-reads', []):
        (c,), pairs = read_parts(node, 1)
        if c.text in defaults and None is defaults[c.text] is option(pairs, ':init'):
            yield c.text, node.line


@rule('PORT-30')
def control_without_start(facts):
    for name, line in unstarted_controls(facts):
        yield Finding('E-PORT-02', line, f'(control {name}) hat vor der ersten Nachricht keinen Startwert')
```
