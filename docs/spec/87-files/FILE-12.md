---
type: rule
id: FILE-12
title: "Eine Stimme je audio"
status: decided
decisions:
  - "[[ADR-0133]]"
---
# FILE-12 Eine Stimme je audio

> Jedes `audio` im Programm ist eine eigene Stimme; gibt ein Tick sie nicht mehr aus, endet sie mit einer Blende von höchstens einem Block.

Satz N12 zu P8 ([[ADR-0133]]). Wird `da` falsch, ist der Ton nach einem Block aus; wird es wieder wahr, ist es der erste Tick einer neuen Stimme ([[FILE-10]]). `voices_played` sagt für jeden Tick von `main`, was jede Stimme an einem Gerät tut:

```pycon
>>> text = '''(Sound gong :file "gong.wav")
... (AudioOut boxen)
... (let [n (+ (prev n -1) 1)]
...   (output boxen (if (= n 3) (silence) (audio gong))))
... ;; @ 0 gong (Sound :duration 1.5)'''
>>> voices_played(text, 'boxen', 6)
[['gong wartet'], ['gong spielt'], ['gong spielt'], ['gong endet'], ['gong wartet'], ['gong spielt']]
```

Zwei `audio` sind zwei Stimmen, auch von demselben Ton, und auch eine, die in einem Tick gar nichts mehr ausgibt, endet:

```pycon
>>> text = '''(Sound gong :file "gong.wav")
... (AudioOut boxen)
... (let [n (+ (prev n -1) 1)]
...   (when (< n 2)
...     (output boxen (+ (audio gong) (if (= n 1) (audio gong (seconds 1.0)) (silence))))))
... ;; @ 0 gong (Sound :duration 1.5)'''
>>> voices_played(text, 'boxen', 4)
[['gong wartet'], ['gong spielt', 'gong wartet'], ['gong endet', 'gong endet'], []]
```

Ein Ton, der bis zu 40 ms daneben liegt, spielt weiter ([[FILE-08]]). Die Stimme beginnt hier mit dem zweiten Tick und liegt damit 16,7 ms hinter `t`; dann springt `t` um 23 ms:

```pycon
>>> text = '''(Sound gong :file "gong.wav")
... (AudioOut boxen)
... (let [t (+ (prev t (seconds 0.0)) tick-dt)]
...   (output boxen (audio gong (if (< t (seconds 0.04)) t (+ t (seconds 0.023))))))
... ;; @ 0 gong (Sound :duration 1.5)'''
>>> voices_played(text, 'boxen', 4)
[['gong wartet'], ['gong spielt'], ['gong spielt'], ['gong spielt']]
```

## Modell

```python
def voices_played(text, target, ticks):
    """For each tick of main what the host does with each voice at an output for sound, in the order in which the voices began."""
    given, runs, out = dict(run_until(text, ticks).given.get(target, [])), {}, []
    for k in range(ticks):
        now = given.get(DISPLAY.time(k), Audio()).voices
        voices = {(v.call, [w.call for w in now[:n]].count(v.call)): v for n, v in enumerate(now)}           # FILE-96
        ends = [f'{runs[call][0]} endet' for call in runs if call not in voices]
        runs = {call: (v.name, runs.get(call, ('', []))[1] + [(DISPLAY.time(k), v.t)]) for call, v in voices.items()}
        out.append(ends + [f'{name} {followed(ticks_, SECOND // 25)[-1][0]}' for name, ticks_ in runs.values()])
    return out
```
