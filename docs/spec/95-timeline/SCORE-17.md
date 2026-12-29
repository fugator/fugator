---
type: rule
id: SCORE-17
title: "Der Stand"
status: decided
decisions:
  - "[[ADR-0195]]"
---
# SCORE-17 Der Stand

> Der Stand einer Partitur ist die Stelle, an der `record` zuletzt in sie geschrieben hat; eine, in die es nie geschrieben hat, hat keinen.

Aus der Durchsicht des Dokuments ([[ADR-0195]]). Ohne ihn wüsste die Mitschrift nach einem Sprung zurück nicht, wie weit sie schon ist, wenn der letzte Clip lange davor begann. Hier läuft die 1 seit 0 s, die Mitschrift ist bis 3 s gekommen, und der Sprung zurück auf 1 s ändert nichts mehr daran ([[SCORE-18]]):

```fuga clean value=[1],[1],[1],[1],[1]
(let [n   (+ (prev n -1) 1)
      log (record (prev log (score Int)) (seconds (if (< n 4) n 1)) (if (< n 4) 1 2))]
  (for-each [c (clips log)] c.what))
```

Eine Partitur, die ein Programm gebaut hat, hat keinen Stand; an sie hängt `record` ab dem letzten Clip an:

```fuga clean value=[1|2]
(for-each [c (clips (record (score [(clip 1 (seconds 0))]) (seconds 1) 2))] c.what)
```

Das Modell zeigt ihn hinter `@`:

```pycon
>>> s = run_text('(record (score Int) (seconds 3) 1)', 1)[0][0]
>>> str(s).split(']')[-1], s.reach == 3 * SECOND
('+1@762048000000', True)
```

## Modell

```python
score_signature('record', [SCORE_A, DURATION, CARRIED], {':from': (DURATION, '(seconds 0)')}, SCORE_A, [('Eq', 'a')])


@form('record')
def eval_record(node, env, run):
    (s, k, x), options = score_values(node, env, run)
    last = s.clips[-1] if s.clips else None
    if s.reach is not None and k.units < s.reach or last is not None and k.units < field_of_clip(last, 'at').units:
        return s                                         # SCORE-18
    if not GUARD['finite'](x):
        return s                                         # SCORE-26
    t, opened = options.get(':from'), last is not None and end_of_clip(last) is None
    if opened and is_equal(field_of_clip(last, 'what'), x) and (t is None or 1000 * abs(time_in(last, k.units) - t.units) < SECOND):
        return replace(s, reach=k.units)                 # SCORE-20, SCORE-24
    clips = list(s.clips)
    if opened:
        clips.pop()
        if field_of_clip(last, 'at') != k:               # SCORE-25
            clips.append(with_fields(last, until=Case('Some', (k,))))
    new = Record(CLIP, tuple(zip(fields_of_clip(None), (s.free, x, k, Case('None', ()), t or Duration(0), Duration(0), Duration(0)))))
    return in_their_order([*clips, new], s.free + 1, k.units)
```
