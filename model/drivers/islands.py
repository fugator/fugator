"""islands.py: every state two islands on the raster reach while they send each other messages.

Not a rule and not part of the specification: a driver. For each pair of islands below it walks the
automaton of the chapter 60-islands breadth first until no new state comes (formal.md 13.5, KR22):
from every state, every island the model lets take a turn takes it. A tick begins only if its time
lies within the first 1/HORIZON second of show time; a tick that began also ends. It looks for
  * readings on which a guarantee about readings fails (the functions registered with @guarantee(…, 'reading')),
  * beginnings of a tick on which a guarantee about what lay there, what it read and what it left fails
    (@guarantee(…, 'begin')),
  * steps on which the model fails,
and it counts the states, the steps that stop at an open question, and for every message the ticks
of the receiver that can read it.
"""
from collections import deque

HORIZON = 30         # the run covers the first 1/30 second of show time

PAIRS = (            # (name, ticks per second, how many messages each of its first ticks sends), for both islands
    (('a', 120, (1, 1, 1, 1)), ('b', 120, (1, 1, 1, 1))),     # the same raster: a tick at the send time does not read
    (('a', 60, (1, 1)), ('b', 120, (1, 1, 1, 1))),            # b reads none, one or two messages in a tick
    (('a', 165, (1,) * 6), ('b', 120, (1, 1, 1, 1))),         # a rate that does not divide the second
    (('a', 120, (1, 0, 1, 1)), ('b', 50, (1, 1))),            # several messages in one tick, ordered by send time
    (('a', 120, (2, 1)), ('b', 120, (1, 1, 1, 1))),           # two messages with the same send time
)


def describe(pair):
    return ' and '.join(f"{name} at {rate} sending {','.join(map(str, sends)) or 'nothing'}" for name, rate, sends in pair)


def explore(api, pair):
    """Walk every state the pair reaches. Gives the states, the readings, the stops at open questions,
    what violates a guarantee, which ticks can read each message, and which readings each tick can have."""
    islands = tuple(api.Island(name, rate, sends) for name, rate, sends in pair)
    horizon = api.SECOND // HORIZON
    start = (api.Side(), api.Side())
    seen, todo = {start}, deque([start])
    readings, stops, found, targets, read = 0, {}, [], {}, {}
    while todo:
        sides = todo.popleft()
        for i in api.turns(islands):
            if not sides[i].busy and api.tick_time(islands[i].rate, sides[i].begun) >= horizon:
                continue
            try:
                (name, k, kind, messages), after = api.take_turn(islands, sides, i)
            except api.Unspecified as stop:
                stops[stop.question] = stops.get(stop.question, 0) + 1
                continue
            if kind == 'begins':
                readings += 1
                read.setdefault((name, k), set()).add(tuple((m.sender, m.tick, m.n) for m in messages))
                lay, left = (tuple(m for _, m in side.inbox) for side in (sides[i], after[i]))
                for ident, (about, holds) in api.GUARANTEES.items():
                    if about == 'reading' and not holds(islands[i], k, messages):
                        found.append(f'{ident} does not hold: with {describe(pair)}, {name} tick {k} reads {messages}')
                    if about == 'begin' and not holds(islands[i], k, lay, messages, left):
                        found.append(f'{ident} does not hold: with {describe(pair)}, {name} tick {k} finds {lay}, reads {messages} and leaves {left}')
            else:
                for j, m in messages:
                    targets.setdefault((m.sender, m.tick, m.n), set()).add(j)
            if after not in seen:
                seen.add(after)
                todo.append(after)
    return len(seen), readings, stops, found, targets, read


def verdicts(api):
    """Every pair with what the model says about it; `risk` compares these between two states of the model."""
    if not hasattr(api, 'take_turn'):                # a model without islands, such as the base of the change that adds them
        return
    for pair in PAIRS:
        try:
            _, _, stops, _, targets, read = explore(api, pair)
        except Exception as e:                       # noqa: BLE001
            yield describe(pair), ('crash', f'{type(e).__name__}: {e}')
            continue
        if stops:
            yield describe(pair), ('open', min(stops, key=api.by_number))
        else:
            yield describe(pair), ('determined', (sorted((key, sorted(ticks)) for key, ticks in targets.items()),
                                                  sorted((key, sorted(seen)) for key, seen in read.items())))


def run(api):
    states = readings = 0
    stops, found, spread = {}, [], []
    for pair in PAIRS:
        try:
            count, read, stop, bad, targets, _ = explore(api, pair)
        except Exception as e:                       # noqa: BLE001
            found.append(f'{type(e).__name__} with {describe(pair)}: {e}')
            continue
        states, readings = states + count, readings + read
        for question, n in stop.items():
            stops[question] = stops.get(question, 0) + n
        found += bad
        spread += [(len(ticks), key, sorted(ticks), pair) for key, ticks in targets.items()]
    many = [s for s in spread if s[0] > 1]
    yield 'ok', (f'{len(PAIRS)} pairs of islands, every tick in the first 1/{HORIZON} second: {states} states, '
                 f'{readings} readings, {sum(stops.values())} steps not determined')
    if stops:
        yield 'ok', 'not determined because of: ' + ', '.join(f'{q} {n}' for q, n in sorted(stops.items(), key=lambda kv: -kv[1]))
    if many:
        n, (sender, tick, _), ticks, pair = max(many, key=lambda s: s[0])
        receiver = pair[1][0] if pair[0][0] == sender else pair[0][0]
        yield 'ok', (f'{len(many)} of {len(spread)} messages can go to more than one tick of the receiver, depending on how the '
                     f'islands interleave; for example, with {describe(pair)}, the message of {sender} tick {tick} to {receiver} tick '
                     + ', '.join(map(str, ticks)))
    for text in found[:12]:
        yield 'FOUND', text
    if len(found) > 12:
        yield 'FOUND', f'and {len(found) - 12} more'
