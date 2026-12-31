---
type: rule
id: MEDIA-01
title: "Ein Ton über einen Swap"
status: decided
decisions:
  - "[[ADR-0165]]"
  - "[[ADR-0183]]"
---
# MEDIA-01 Ein Ton über einen Swap

> Ändert ein Swap das Programm, führt im ersten Tick danach im Ton eines Ausgangs das n-te Vorkommen einer Quelle das n-te weiter, das dieselbe Quelle dort im Tick davor hatte; in einem `for-each` zählen zuerst die mit demselben Schlüssel für sich, danach alle übrigen zusammen.

Der Wortlaut steht so in [[ADR-0183]] und sagt als ganzer Satz, was hier vorher stand: „Ändert ein Swap das Programm, führt im ersten Tick danach im Ton eines Ausgangs das n-te Vorkommen einer Quelle das n-te weiter, das dieselbe Quelle dort im Tick davor hatte.“, Satz 1 von [[ADR-0165]]. Wer während der Show speichert, unterbricht die Musik nicht. Ob es dieselbe Quelle ist, sagt [[DEVICE-53]]; die Stelle im Programm zählt nicht, denn sie ist in der neuen Fassung oft eine andere. Hier wird die Musik nach drei Ticks halb so laut. Ihre Stimme spielt weiter, und der Faktor gleitet in diesem einen Tick von 1.0 auf 0.5, wie von jedem Tick zum nächsten ([[FILE-23]]):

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

Klingt in einem `for-each` jedes Element für sich ([[FILE-96]]), findet der Swap zuerst die Stimme mit demselben Schlüssel. Hier nimmt er den ersten von drei Besuchern aus dem Text und macht die anderen leiser; ihre Klänge spielen weiter. Bekommt dabei einer einen neuen Schlüssel, führt er die Stimme fort, die übrig ist, und so auch, wenn der `for-each` ganz wegfällt:

```pycon
>>> foyer = '''(Sound summen :file "summen.wav")
... (AudioOut boxen)
... (let [t (+ (prev t (seconds 0.0)) tick-dt)]
...   (output boxen (fold (silence)
...                   (for-each [b [1 2 3] :key b] (audio summen (+ t (seconds (* 0.5 (float b))))))
...                   (fn [a b] (+ a b)))))
... ;; @ 0 summen (Sound :duration 9.0)'''
>>> leiser = foyer.replace('[1 2 3]', '[2 3]').replace('(audio summen', '(* 0.5 (audio summen').replace('))))))\n', ')))))))\n')
>>> voices_played(foyer, 'boxen', 5, [(3, leiser)])[2:]
[['summen spielt', 'summen spielt', 'summen spielt'], ['summen endet', 'summen spielt', 'summen spielt'], ['summen spielt', 'summen spielt']]
>>> voices_played(foyer, 'boxen', 4, [(3, foyer.replace('[1 2 3]', '[3 4 2]'))])[3]
['summen spielt', 'summen springt', 'summen spielt']
>>> voices_played(foyer, 'boxen', 4, [(3, foyer.replace('(fold (silence)', '(+ (audio summen (+ t (seconds 0.5)))').replace('(for-each [b [1 2 3] :key b] (audio summen (+ t (seconds (* 0.5 (float b))))))', '(audio summen (+ t (seconds 1.0)))').replace('(fn [a b] (+ a b))', '(silence)'))])[3]
['summen endet', 'summen spielt', 'summen spielt']
```

Dasselbe gilt für eine Liste in einer Liste, auch wenn die innere in einem `fn` steht: Ein Klang hat dann zwei Schlüssel, den des Besuchers und seinen eigenen. Hier schreibt der Swap die innere aus dem `fn` in den Körper und nimmt die 10 heraus. Die Klänge der 20 spielen weiter:

```pycon
>>> kopf, ende = """(Sound summen :file "summen.wav")
... (AudioOut boxen)
... (let [t (+ (prev t (seconds 0.0)) tick-dt)""", "\n;; @ 0 summen (Sound :duration 9.0)"
>>> innen = "(fold (silence) (for-each [c [10 20] :key c] (audio summen (+ t (seconds (* 0.5 (float (+ b c))))))) (fn [a b] (+ a b)))"
>>> aussen = "\n  (output boxen (fold (silence) (for-each [b [1 2] :key b] KLANG) (fn [a b] (+ a b)))))"
>>> im_fn = kopf + "\n      klang (fn [b] " + innen + ")]" + aussen.replace("KLANG", "(klang b)") + ende
>>> im_koerper = kopf + "]" + aussen.replace("KLANG", innen) + ende
>>> voices_played(im_fn, 'boxen', 4, [(3, im_koerper.replace('[10 20]', '[20]'))])[3]
['summen endet', 'summen endet', 'summen spielt', 'summen spielt']
>>> voices_played(im_koerper, 'boxen', 4, [(3, im_fn.replace('[10 20]', '[20]'))])[3]
['summen endet', 'summen endet', 'summen spielt', 'summen spielt']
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
    return [as_code(t) for t in before.islands.trees] == [as_code(t) for t in after.islands.trees]


def keys_of(place):
    """The keys of the elements a voice lies in, from the outside in."""
    return [step[1] for step in place[0] if isinstance(step, tuple) and step[0] == EACH]


def over_a_swap(runs, voices, kept):
    """The voices of the tick before a swap by the places of the first tick behind it: the n-th that a source gives goes
    on with the n-th that it gave before, first by the keys of the elements they lie in, then of all that are left; those
    that are left then end. kept: the sources that are the same."""
    left, out = dict(runs), {}
    for by_key in (True, False):
        for place, voice in voices.items():
            before = [p for p, run in left.items() if run[0] == voice.name and voice.name in kept
                      and (not by_key or keys_of(p) == keys_of(place) != [])]
            if place not in out and before:
                out[place] = left.pop(before[0])
    return out | {('ends', n): run for n, run in enumerate(left.values())}
```
