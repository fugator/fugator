---
type: rule
id: DEVICE-102
title: "Nachrichten an ein Gerät, das nicht da ist"
status: decided
decisions:
  - "[[ADR-0124]]"
---
# DEVICE-102 Nachrichten an ein Gerät, das nicht da ist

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
    """The messages that reach a device, in their order: those given while it is there and all of whose numbers are finite."""
    def there(time):
        letters = [l.value for l in islands.letters.get((device, THERE), []) if l.message.sent <= time]
        return letters[-1] if letters else islands.present[device]
    return [m for time, m in islands.given.get(device, []) if there(time) and is_sent(m)]
```
