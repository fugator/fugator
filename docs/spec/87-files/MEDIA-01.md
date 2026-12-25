---
type: rule
id: MEDIA-01
title: "Ein Ton über einen Swap"
status: proposed
decisions:
  - "[[ADR-0165]]"
---
# MEDIA-01 Ein Ton über einen Swap

> Ändert ein Swap das Programm, führt im ersten Tick danach im Ton eines Ausgangs das n-te Vorkommen einer Quelle das n-te weiter, das dieselbe Quelle dort im Tick davor hatte.

Satz 1 von [[ADR-0165]]. Wer während der Show speichert, unterbricht die Musik nicht. Ob es dieselbe Quelle ist, sagt [[DEVICE-53]]; die Stelle im Programm zählt nicht, denn sie ist in der neuen Fassung oft eine andere. Hier wird die Musik nach drei Ticks halb so laut. Ihre Stimme spielt weiter, und der Faktor gleitet in diesem einen Tick von 1.0 auf 0.5, wie von jedem Tick zum nächsten ([[FILE-23]]):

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
>>> def factors(text, swapped, ticks):
...     s, out = begin(read(text), {}, text=text), []
...     for k in range(ticks):
...         s = swapped_with_files(s, swapped) if k == 3 else s
...         while s.done['main'] <= k:
...             given = next_instant(s.islands, s.cells, s.done)
...         out += [voice.factor for voice in dict(s.islands.given['boxen'])[DISPLAY.time(k)].voices]
...     return out
>>> factors(musik, leiser, 5)
[1.0, 1.0, 1.0, 0.5, 0.5]
>>> [gliding(*factors(musik, leiser, 5)[2:4], k, 800) for k in (0, 400)]
[1.0, 0.75]
```

Liest die neue Fassung unter demselben Namen eine andere Datei oder dieselbe unter einem anderen, ist es eine andere Quelle: Die alte Stimme endet, und eine neue beginnt. Auch ein Ausgang mit einem anderen Namen ist ein anderer; öffnet der Host ihn nur neu ([[DEVICE-54]]), spielt die Stimme dort weiter, wo sie dann wäre.

```pycon
>>> musik = '''(Sound musik :file "musik.wav")
... (AudioOut boxen)
... (let [t (+ (prev t (seconds 0.0)) tick-dt)]
...   (output boxen (audio musik t)))
... ;; @ 0 musik (Sound :duration 9.0)'''
>>> voices_played(musik, 'boxen', 5, [(3, musik.replace('musik.wav', 'walzer.wav'))])
[['musik wartet'], ['musik spielt'], ['musik spielt'], ['musik endet', 'musik wartet'], ['musik spielt']]
>>> voices_played(musik, 'boxen', 5, [(3, musik.replace('musik', 'lied').replace('lied.wav', 'musik.wav'))])
[['musik wartet'], ['musik spielt'], ['musik spielt'], ['musik endet', 'lied wartet'], ['lied spielt']]
>>> voices_played(musik, 'boxen', 5, [(3, musik.replace('(AudioOut boxen)', '(AudioOut boxen :channels 1)'))])
[['musik wartet'], ['musik spielt'], ['musik spielt'], ['musik spielt'], ['musik spielt']]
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

Ist die neue Fassung dieselbe oder nur anders geschrieben, ändert der Swap nichts ([[ZS-26]]), und jede Stimme geht weiter wie von jedem Tick zum nächsten ([[FILE-96]]). Hier beginnt die zweite Stelle im ersten Tick nach dem Swap, während die erste endet; sie führt sie nicht weiter:

```pycon
>>> wechsel = '''(Sound musik :file "musik.wav")
... (AudioOut boxen)
... (let [t (+ (prev t (seconds 0.0)) tick-dt)]
...   (output boxen (if (< t (seconds 0.058)) (audio musik t) (audio musik (+ t (seconds 1.0))))))
... ;; @ 0 musik (Sound :duration 9.0)'''
>>> anders_geschrieben = wechsel.replace('(+ t (seconds 1.0))', '(|> t (+ (seconds 1.0)))')
>>> voices_played(wechsel, 'boxen', 4) == voices_played(wechsel, 'boxen', 4, [(3, anders_geschrieben)])
True
>>> voices_played(wechsel, 'boxen', 4)[3], voices_played(wechsel, 'boxen', 4, [(3, wechsel.replace('1.0', '1.5'))])[3]
(['musik endet', 'musik wartet'], ['musik springt'])
```

## Modell

```python
def same_program(before, after):
    """Did nothing happen between two ticks, or a swap to a version that says the same (ZS-26)?"""
    return [text_of(t) for t in before.islands.trees] == [text_of(t) for t in after.islands.trees]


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
