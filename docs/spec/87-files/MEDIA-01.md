---
type: rule
id: MEDIA-01
title: "Ein Ton über einen Swap"
status: proposed
decisions:
  - "[[ADR-0165]]"
---
# MEDIA-01 Ein Ton über einen Swap

> Im ersten Tick nach einem Swap führt im Ton eines Ausgangs das n-te Vorkommen einer Quelle das n-te weiter, das dieselbe Quelle dort im Tick davor hatte.

Satz 1 von [[ADR-0165]]. Wer während der Show speichert, unterbricht die Musik nicht. Ob es dieselbe Quelle ist, sagt [[DEVICE-53]]; die Stelle im Programm zählt nicht, denn sie ist in der neuen Fassung eine andere. Hier wird die Musik nach drei Ticks halb so laut, und das gleitet, wie von jedem Tick zum nächsten ([[FILE-23]]):

```pycon
>>> musik = '''(Sound musik :file "musik.wav")
... (AudioOut boxen)
... (let [t (+ (prev t (seconds 0.0)) tick-dt)]
...   (output boxen (audio musik t)))
... ;; @ 0 musik (Sound :duration 9.0)'''
>>> leiser = musik.replace('(audio musik t)', '(* 0.5 (audio musik t))')
>>> voices_played(musik, 'boxen', 6, [(3, leiser)]) == voices_played(musik, 'boxen', 6)
True
>>> voices_played(musik, 'boxen', 6)
[['musik wartet'], ['musik spielt'], ['musik spielt'], ['musik spielt'], ['musik spielt'], ['musik spielt']]
```

Liest die neue Fassung unter demselben Namen eine andere Datei, ist es eine andere Quelle: Die alte Stimme endet, und eine neue beginnt.

```pycon
>>> musik = '''(Sound musik :file "musik.wav")
... (AudioOut boxen)
... (let [t (+ (prev t (seconds 0.0)) tick-dt)]
...   (output boxen (audio musik t)))
... ;; @ 0 musik (Sound :duration 9.0)'''
>>> voices_played(musik, 'boxen', 5, [(3, musik.replace('musik.wav', 'walzer.wav'))])
[['musik wartet'], ['musik spielt'], ['musik spielt'], ['musik endet', 'musik wartet'], ['musik spielt']]
```

Gibt die alte Fassung eine Quelle zweimal und die neue einmal, geht das erste Vorkommen weiter, wie in [[FILE-96]], und springt, wenn es weiter als 40 ms weg ist ([[FILE-09]]); das zweite endet:

```pycon
>>> musik = '''(Sound musik :file "musik.wav")
... (AudioOut boxen)
... (let [t (+ (prev t (seconds 0.0)) tick-dt)]
...   (output boxen (audio musik t)))
... ;; @ 0 musik (Sound :duration 9.0)'''
>>> zweimal = musik.replace('(audio musik t)', '(+ (audio musik t) (audio musik (+ t (seconds 1.0))))')
>>> voices_played(zweimal, 'boxen', 4, [(2, musik)])
[['musik wartet', 'musik wartet'], ['musik spielt', 'musik spielt'], ['musik endet', 'musik spielt'], ['musik spielt']]
>>> voices_played(zweimal, 'boxen', 4, [(2, musik.replace('musik t', 'musik (+ t (seconds 1.0))'))])
[['musik wartet', 'musik wartet'], ['musik spielt', 'musik spielt'], ['musik endet', 'musik springt'], ['musik spielt']]
>>> voices_played(musik, 'boxen', 4, [(2, zweimal)])
[['musik wartet'], ['musik spielt'], ['musik spielt', 'musik wartet'], ['musik spielt', 'musik spielt']]
```

## Modell

```python
def over_a_swap(runs, voices, kept):
    """The voices of the tick before a swap by the places of the first tick behind it: the n-th that a source gives goes
    on with the n-th that it gave before, and those that are left end. kept: the sources that are the same."""
    left, out = list(runs.values()), {}
    for place, voice in voices.items():
        run = next((run for run in left if run[0] == voice.name and voice.name in kept), None)
        if run is not None:
            left.remove(run)
            out[place] = run
    return out | {('ends', n): run for n, run in enumerate(left)}
```
