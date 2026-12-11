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

Aus F6, Folge 2 ([[ADR-0056]]), als Satz N15: Ohne `:init` am Leser ist es `E-PORT-02` ([[PORT-07]]). Ob `:default` Pflicht ist, entscheidet NK. Mit `:init` am Leser ist es gültig. Was `show` für ein Control ohne `:default` sendet, solange das Pult nichts gibt, kennt das Modell nicht, und sein Lauf hält dort an (Kasten `sources` in [[61-ports]]).

```fuga finding=E-PORT-02@2
(Control c)
(control c)
```

```fuga clean open=sources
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
@rule('PORT-30')
def control_without_start(facts):
    defaults = {c.items[1].text: option(read_parts(c, 1)[1], ':default') for c in reversed(facts.notes.get('controls', []))}
    for node in facts.notes.get('control-reads', []):
        (c,), pairs = read_parts(node, 1)
        if c.text in defaults and None is defaults[c.text] is option(pairs, ':init'):
            yield Finding('E-PORT-02', node.line, f'(control {c.text}) hat vor der ersten Nachricht keinen Startwert')
```
