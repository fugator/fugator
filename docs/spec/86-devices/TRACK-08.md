---
type: rule
id: TRACK-08
title: "Eine neue Nummer oder die alte"
status: decided
decisions:
  - "[[ADR-0169]]"
---
# TRACK-08 Eine neue Nummer oder die alte

> Wer dazukommt, bekommt die `id`, die er schon hatte, wenn der Sensor ihn wiedererkennt, und sonst eine, die noch niemand hatte, auch nicht vor einem Neustart.

Satz N8 zu P3 ([[ADR-0169]]). So erbt nie ein Fremder den Zustand eines anderen, auch nicht in einer Island mit `:resume true`, die ihren nach einem Neustart noch hat ([[STORE-23]]). Ob ein Sensor jemanden wiedererkennt, ist seine Sache.

In einer Sitzung ist jede Messung eine Liste von Leuten; wer es ist, steht dort so, wie der Sensor es erkennt. `A` ist da, `B` kommt dazu, `A` geht und kommt wieder, und dann kommt `C`. Nach einem Neustart ist die nächste neue Person die 4:

```pycon
>>> da = {'pelvis': (0, 0, 2000)}
>>> def nummern(*messungen, **mehr):
...     return [[b.fields[0][1] for b in bodies] for bodies in tracked([[(wer, da) for wer in leute] for leute in messungen], **mehr)]
>>> nummern('A', 'BA', 'B', 'AB', 'BC')
[[1], [1, 2], [2], [1, 2], [2, 3]]
>>> nummern('D', given=3)
[[4]]
```

## Modell

```python
def tracked(measurements, up=(0, -1, 0), given=0):
    """What a Tracker delivers at bodies for each measurement of its sensor. A measurement has (who, places) for each
    person: whom the sensor takes them for, and where it sees or guesses which joint. given is the highest id anyone had."""
    ids, last, out = {}, {}, []
    for people in measurements:
        bodies = []
        for who, places in people:
            if JOINTS['pos'] not in places:                                   # TRACK-06
                continue
            if who not in ids:
                given += 1
                ids[who] = given
            now = {field: in_the_room(places[joint], up) for field, joint in JOINTS.items() if joint in places}
            last[who] = {**dict.fromkeys(JOINTS, now['pos']), **last.get(who, {}), **now}                 # TRACK-05
            bodies.append(Record('Body', (('id', ids[who]), *last[who].items())))
        out.append(sorted(bodies, key=lambda body: body.fields[0][1]))        # TRACK-09
    return out
```
