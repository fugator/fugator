---
type: rule
id: DEVICE-46
title: "ready?"
status: decided
decisions:
  - "[[ADR-0124]]"
---
# DEVICE-46 ready?

> `(ready? g)` ist wahr, sobald in diesem oder einem früheren Tick eine Nachricht von `g` zugestellt ist.

Satz N46 zu P9 ([[ADR-0124]]). Danach bleibt es wahr, auch wenn das Gerät verschwindet; `ok?` kann wieder falsch werden.

```fuga clean value=false,false,true,true,true,true
(Gpio knopf :pin 17)
(ready? knopf)
;; @ 2 knopf pressed
;; @ 6 knopf :gone
```

## Modell

```python
@form('ready?')
def eval_ready(node, env, run):
    return since_heard(run.island, node.items[1].text) is not None
```
