---
type: rule
id: SRC-21
title: "fired? nennt einen Trigger, control keinen"
status: decided
decisions:
  - "[[ADR-0090]]"
diagnostic: E-QUELLE-03
---
# SRC-21 `fired?` nennt einen Trigger, `control` keinen

> Nennt `fired?` keinen Trigger oder `control` einen Trigger, meldet der Prüfer `E-QUELLE-03`.

Aus F6 ([[ADR-0090]]), als Satz N21. Kann ein Modul außerhalb des Programms den Namen bringen, hält das Modell am Kasten `library-modules` an ([[70-modules]]), wie an einem Control ([[PORT-18]]).

```fuga finding=E-QUELLE-03@2
(Control hell :default 0.5)
(fired? hell)
```

```fuga finding=E-QUELLE-03@2
(Trigger leeren)
(control leeren :init 0.0)
```

```fuga finding=E-QUELLE-03@1
(fired? leeren)
```

```fuga clean open=library-modules
(use core show)
(fired? go)
```

```fuga clean value=false,false,false
(Trigger leeren)
(fired? leeren)
```

Der Befund nennt den Trigger:

```pycon
>>> list(not_a_trigger(gather(read('(Trigger leeren)\n(control leeren :init 0.0)'))))
[Finding(code='E-QUELLE-03', line=2, text='leeren ist ein Trigger, kein Control')]
```

## Modell

```python
@rule('SRC-21')
def not_a_trigger(facts):
    triggers = island_heads(facts.top).triggers
    for node in facts.notes.get('fired-reads', []):
        if node.items[1].text not in triggers and not from_show_outside('show', node, facts):
            yield Finding('E-QUELLE-03', node.line, f'{node.items[1].text} ist kein Trigger')
    for node in facts.notes.get('control-reads', []):
        if node.items[1].text in triggers:
            yield Finding('E-QUELLE-03', node.line, f'{node.items[1].text} ist ein Trigger, kein Control')
```
