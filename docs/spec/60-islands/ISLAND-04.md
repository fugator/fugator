---
type: rule
id: ISLAND-04
title: "Parallel"
status: proposed
source: "korpus/befunde.md E15"
---
# ISLAND-04 Parallel

> Islands rechnen parallel.

Der Satz schließt in E15 eine Reihe ab, nach "Kein Lesen im selben Tick zwischen Islands" und "Verzögerung summiert sich pro Station". Im Automaten heißt er: Jede der beiden Islands kann jederzeit ihren nächsten Schritt tun, gleich was die andere gerade tut, und ein Tick der einen Island kann beginnen und enden, während ein Tick der anderen rechnet. Wer "parallel" als "abwechselnd" liest oder einen Tick als einen einzigen Schritt, lässt Abläufe weg, die es gibt.

Beide Islands dürfen den nächsten Schritt tun, und b beginnt und beendet zwei Ticks, während a Tick 0 rechnet (gezeigt ist nur, wer welchen Tick beginnt oder beendet):

```pycon
>>> a, b = Island('a', 60, (1,)), Island('b', 120)
>>> turns((a, b))
(0, 1)
>>> [step[:3] for step in play((a, b), (0, 1, 1, 1, 1, 0))]
[('a', 0, 'begins'), ('b', 0, 'begins'), ('b', 0, 'ends'), ('b', 1, 'begins'), ('b', 1, 'ends'), ('a', 0, 'ends')]
```

Ebenso rechnet a einen ganzen Tick, während b Tick 0 rechnet:

```pycon
>>> a, b = Island('a', 60, (1,)), Island('b', 120)
>>> [step[:3] for step in play((a, b), (1, 0, 0, 1))]
[('b', 0, 'begins'), ('a', 0, 'begins'), ('a', 0, 'ends'), ('b', 0, 'ends')]
```

Was daraus für die Zustellung folgt, sagen [[ISLAND-05]] und [[ISLAND-07]].

## Modell

```python
def turns(islands):
    """Which island may take the next step: each of them, whatever the other one is doing."""
    return tuple(range(len(islands)))


def take_turn(islands, sides, i):
    """Island i takes its next step: it ends the tick it computes, or it begins its next one."""
    me, you = sides[i], sides[1 - i]
    if me.busy:
        happened, me, you = end_tick(islands[i], me, islands[1 - i], you)
    else:
        happened, me = begin_tick(islands[i], me)
    return happened, (me, you) if i == 0 else (you, me)
```
