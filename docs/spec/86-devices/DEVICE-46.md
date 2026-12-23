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

Eine Island im Sample-Takt bekommt ein Event einen Block später ([[ISLAND-33]]), und so lange ist auch `ready?` falsch. Der Druck kommt 1/120 s nach dem Start, das ist Sample 400; ein Wert an `held` kommt mit dem nächsten Block an, der Druck an `pressed` im ersten Sample nach 400 + 256:

```pycon
>>> text = '(Gpio knopf :pin 17)\n(defisland klang :tick 48000 :block 256 :out [(n Int :init 0)] (send (if (ready? knopf) 1 0) -> n))\n0\n;; @ 1 knopf '
>>> [[e[0][1] for v, e in run_islands(read(text), 'klang', 700, text=text + line)].index(1) for line in ('held true', 'pressed')]
[512, 657]
```

## Modell

```python
@form('ready?')
def eval_ready(node, env, run):
    return since_heard(run.island, node.items[1].text) is not None
```
