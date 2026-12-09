---
type: rule
id: ISLAND-04
title: "Parallel"
status: proposed
source: "korpus/befunde.md E15"
---
# ISLAND-04 Parallel

> Islands rechnen parallel.

Der Satz steht in E15 zwischen "Kein Lesen im selben Tick zwischen Islands" und "Verzögerung summiert sich pro Station". Im Automaten heißt er: Jede der beiden Islands kann jederzeit ihren nächsten Schritt tun, gleich was die andere gerade tut, und ein Tick der einen Island kann beginnen und enden, während ein Tick der anderen rechnet. Wer "parallel" als "abwechselnd" liest oder einen Tick als einen einzigen Schritt, lässt Abläufe weg, die es gibt.

```pycon
>>> a, b = Island('a', 60, (1,)), Island('b', 120)
>>> start = (Side(), Side())
>>> turns((a, b))
(0, 1)
>>> happened, sides = take_turn((a, b), start, 0)
>>> happened, sides
(('a', 0, 'begins', ()), (Side(begun=1, busy=True, inbox=()), Side(begun=0, busy=False, inbox=())))
>>> take_turn((a, b), sides, 0)
(('a', 0, 'ends', ((1, Message(sender='a', tick=0, n=0, sent=0)),)),
 (Side(begun=1, busy=False, inbox=()), Side(begun=0, busy=False, inbox=((1, Message(sender='a', tick=0, n=0, sent=0)),))))
```

Endet der Tick 0 von a erst, nachdem b seine Ticks 0 und 1 gerechnet hat, liest b Tick 2 die Nachricht, nicht b Tick 1. Welcher Tick sie liest, hängt also davon ab, wie die Schritte der beiden Islands ineinandergreifen; darum schreibt kern 7 Nr. 6 ihn ins Journal (Kasten `journal`).

```pycon
>>> a, b = Island('a', 60, (1,)), Island('b', 120)
>>> happened, sides = take_turn((a, b), (Side(), Side()), 0)
>>> for _ in range(4):
...     happened, sides = take_turn((a, b), sides, 1)
...     print(happened)
('b', 0, 'begins', ())
('b', 0, 'ends', ())
('b', 1, 'begins', ())
('b', 1, 'ends', ())
>>> take_turn((a, b), sides, 0)[0]
('a', 0, 'ends', ((2, Message(sender='a', tick=0, n=0, sent=0)),))
```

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
