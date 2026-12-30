---
type: rule
id: DEVICE-75
title: "Nachrichten an ein Gerät, das nicht da ist"
status: decided
decisions:
  - "[[ADR-0124]]"
---
# DEVICE-75 Nachrichten an ein Gerät, das nicht da ist

> Eine Nachricht an ein Gerät, das nicht da ist, ist verloren.

Satz N102 zu P12 ([[ADR-0124]]). Ein „Go“ von vor zwei Minuten, das nach dem Neustart des Tonrechners ankommt, ist schlimmer als keines.

```pycon
>>> islands = run_until('''(Serial arduino :device "COM3" :out [(wert Float :init 0.0)])
... (let [n (+ (prev n 0) 1)] (when (= n n) (send (if (= n 2) "b" (if (= n 1) "a" "c")) -> arduino)))
... ;; @ 1 arduino :gone
... ;; @ 4 arduino :back''', 3)
>>> received(islands, 'arduino')
['a', 'c']
```

## Modell

```python
def received(islands, device):
    """The messages that reach a device, in their order: those given while it is there that the host sends (DEVICE-99), and
    first what it gets when it is back (PLUG-19)."""
    turns = [(l.message.sent, False, l.value) for l in islands.letters.get((device, THERE), [])]
    there, reached, lost = islands.present[device], [], []
    for time, given, what in sorted(turns + [(time, True, m) for time, m in islands.given.get(device, [])], key=lambda e: e[:2]):
        if given:
            (reached if there else lost).extend([what] if is_sent(what) else [])
        else:
            there = what
            reached += ends_late(islands.heads.devices[device].items[0].text, reached, lost) if there else []
            lost = []
    return reached
```
