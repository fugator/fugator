---
type: rule
id: STEP-09
title: "Wann eine Zeit abläuft"
status: decided
decisions:
  - "[[ADR-0134]]"
---
# STEP-09 Wann eine Zeit abläuft

> `(wait t)` endet in dem ersten Tick, dem bis zu dem Zeitpunkt t Sekunden nach seinem Beginn höchstens ein halbes `tick-dt` fehlt.

S9 des Pakets ([[ADR-0134]], P1, P2). Der Ablauf nimmt das Bild, das dem Zeitpunkt am nächsten liegt. 0.05 Sekunden sind drei Bilder zu 60 je Sekunde; ohne das halbe Bild wären es vier, denn 0.05 ist als `Float` ein wenig größer:

```fuga clean effects=-,-,-,1->p
(sequence (wait 0.05) (send 1 -> p))
```

0.04 Sekunden sind 2,4 Bilder, also zwei, und 0.045 sind 2,7, also drei:

```fuga clean effects=-,-,1->p,-
(sequence (wait 0.04) (send 1 -> p))
```

```fuga clean effects=-,-,-,1->p
(sequence (wait 0.045) (send 1 -> p))
```

Fehlt genau ein halbes Bild, endet er schon: 0.125 Sekunden sind 7,5 Bilder, und er endet in Tick 7:

```fuga clean effects=-,-,-,-,-,-,-,1->p,-
(sequence (wait 0.125) (send 1 -> p))
```

In einer Island mit 30 Ticks je Sekunde sind 0.1 Sekunden drei Ticks, also sechs von `main`; `main` liest jede Nachricht einen Tick später:

```fuga clean value=0,1,1,1,1,1,1,2,2
(defisland a :tick 30 :out [(o Int :init 0)]
  (sequence (send 1 -> o) (wait 0.1) (send 2 -> o)))
(port a o)
```

Eine Zeit ist ein `Float`:

```fuga finding=E-TYP-09@1
(sequence (wait true))
```

## Modell

```python
def runs_out(length, since, beat):
    """Is at most half a period missing until the time since the beginning is this length (LAG-17)?"""
    return 2 * (length - since) <= beat


def still_owed(ago, beat):
    """What is left of a gap for the ticks to come, where something begins so long before its tick (LAG-16)."""
    return max(ago - beat, 0)


def wait_on(node, ago, env, run):
    """One tick in a waiting step: its effects follow the text (EFFECT-14), though c counts before the time and the time before k."""
    start, said = len(run.effects), []

    def asked(e):
        before = len(run.effects)
        v = tried(evaluate, e, env, run)
        said.append((e.path, run.effects[before:]))
        return v

    end = waited(node, ago, asked, run)
    run.effects[start:] = [effect for place, effects in sorted(said, key=lambda s: s[0]) for effect in effects]
    return end


def waited(node, ago, asked, run):
    """Whether the waiting step ends in this tick; `asked` computes one of its expressions."""
    first, options = waiting_parts(node)
    head = node.items[0].text
    until = first if head == 'wait-for' else options.get(':until')
    limit = first if head == 'wait' else options.get(':for', options.get(':timeout'))
    context_of_step(node, run)
    time = lapse(node.path, run)
    v = asked(until) if until is not None else False
    if isinstance(v, NoValue):                            # nobody knows whether it came: it has not (STEP-57)
        v = Case('None', ()) if run.types.get(written(node.path), '').startswith(f'({OPTION} ') else False
    length = asked(limit) if limit is not None else None
    if isinstance(length, NoValue):                       # nor whether the time is over
        limit = None
    elif limit is not None:
        length = duration_of_float(length).units
    since, owed = ago, still_owed(ago or time.beat, time.beat)
    if ago is None:                                       # it began in an earlier tick (STEP-08)
        since = run.cells[(node.path, STANDS)] + time.whole
        if came(v):                                 # c counts before the time (STEP-13)
            return Past(0, answer(v, options))
        if limit is not None and runs_out(length, since, time.beat):
            latest = time.whole                           # so long before this tick the next step may begin (STEP-10)
            if (node.path, OWED) in run.cells:
                latest += run.cells[(node.path, OWED)]    # LAG-16
            return Past(min(since - length, latest), answer(v, options))
    run.fresh[(node.path, STANDS)] = since
    if owed or (node.path, OWED) in run.cells:
        run.fresh[(node.path, OWED)] = owed
    return Stands(asked(first) if head == 'stay' else UNIT)
```

Beginnt etwas in der Periode vor seinem Tick, bleibt von der Lücke nichts übrig:

```pycon
>>> [still_owed(ago, 10) for ago in (5, 10, 30)]
[0, 0, 20]
```
