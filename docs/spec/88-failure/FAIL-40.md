---
type: rule
id: FAIL-40
title: "Hinweis: `:hold` vor einem Port für Events"
status: decided
diagnostic: W-HINWEIS-33
decisions:
  - "[[ADR-0125]]"
---
# FAIL-40 Hinweis: `:hold` vor einem Port für Events

> Geht ein `try` mit `:hold` in ein `send` an einen Port für Events, gibt `check` einen Hinweis.

## Modell

```python
@rule('FAIL-40')
def held_events(facts):
    for node, c, held in tries(facts):
        ports = [k.name for k in kept_after(node.path, facts, False, outward=True, into=True) if k.kind == 'events'] if held else []
        if ports:
            yield Finding('W-HINWEIS-33', node.line, f'mit :hold geht der alte Wert in jedem Tick, in dem er fehlt, noch einmal an {", ".join(dict.fromkeys(ports))}, als neues Event')
```
