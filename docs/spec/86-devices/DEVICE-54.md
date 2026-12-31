---
type: rule
id: DEVICE-54
title: "Ein Gerät, das der Host neu öffnen muss"
status: decided
decisions:
  - "[[ADR-0124]]"
---
# DEVICE-54 Ein Gerät, das der Host neu öffnen muss

> Muss der Host ein Gerät nach einem Swap neu öffnen, verschwindet es für das Programm und kommt wieder.

Satz N54 zu E18 Regel 3 ([[ADR-0124]]). Es lässt los, was gehalten war ([[DEVICE-42]]), und kommt gleich wieder. Neu öffnen muss der Host es, wenn sich etwas ändert außer `:out`, `:in` und `:timeout`; hier hört der Taster auf einen anderen Pin:

```pycon
>>> def after_swap(before, after, lines, ticks=4):
...     s = begin(read(before), {}, text=before + lines)
...     while s.done['main'] < 2:
...         next_instant(s.islands, s.cells, s.done)
...     s = SWAPS[0](s, read(after), False)
...     return [show_value(v) for _ in range(9) for n, v, e in next_instant(s.islands, s.cells, s.done) if n == 'main'][:ticks]
>>> after_swap('(Gpio k :pin 17)\n(port k held)', '(Gpio k :pin 18)\n[(count (port k released)) (if (port k held) 1 0) (if (ok? k) 1 0)]', '\n;; @ 1 k held true')
['[0|1|1]', '[1|0|1]', '[0|0|1]', '[0|0|1]']
>>> after_swap('(Gpio k :pin 17)\n(port k held)', '(Gpio k :pin 17 :timeout 2.0)\n(count (port k released))', '\n;; @ 1 k held true')
['0', '0', '0', '0']
>>> after_swap('(Keyboard t)\n(count (port t held))', '(Keyboard t :device :default)\n(count (port t held))', '\n;; @ 1 t held ["A"]')
['1', '1', '1', '1']
>>> after_swap('(AudioIn m)\n(port m level)', '(AudioIn m :channels 1 :rate 48000)\n(port m level)', '\n;; @ 1 m level 0.5')
['0.5', '0.5', '0.5', '0.5']
```

Was das Gerät dabei loslässt, hält es danach nicht mehr. Verschwindet es später noch einmal, lässt es nur los, was es bis dahin wieder hält ([[DEVICE-42]]): hier erst nichts, dann „A“ und „B“. Ein `released`, das im Drehbuch steht, kommt wie sonst:

```pycon
>>> def after_swap(before, after, lines, ticks=5):
...     s = begin(read(before), {}, text=before + lines)
...     while s.done['main'] < 2:
...         next_instant(s.islands, s.cells, s.done)
...     s = SWAPS[0](s, read(after), False)
...     return [show_value(v) for _ in range(9) for n, v, e in next_instant(s.islands, s.cells, s.done) if n == 'main'][:ticks]
>>> tasten = '\n[(count (port t held)) (count (port t released)) (if (ok? t) 1 0)]'
>>> vorher, nachher = '(Keyboard t)' + tasten, '(Keyboard t :device "Pult")' + tasten
>>> after_swap(vorher, nachher, '\n;; @ 1 t held ["Shift"]\n;; @ 9 t :gone')
['[1|0|1]', '[0|1|1]', '[0|0|1]', '[0|0|0]', '[0|0|0]']
>>> after_swap(vorher, nachher, '\n;; @ 1 t held ["Shift"]\n;; @ 5 t held ["A" "B"]\n;; @ 9 t :gone')
['[1|0|1]', '[2|1|1]', '[2|0|1]', '[0|2|0]', '[0|0|0]']
>>> after_swap(vorher, nachher, '\n;; @ 1 t held ["Shift"]\n;; @ 5 t released "Shift"\n;; @ 9 t :gone\n;; @ 9 t :back')
['[1|0|1]', '[0|2|1]', '[0|0|1]', '[0|0|1]', '[0|0|1]']
```

Fehlt ihm danach eine Angabe, kommt es nicht wieder ([[DEVICE-58]]). Eine Zeile, die es später noch etwas liefern lässt, passt dann nicht zum Programm, wie in einem Lauf ohne Swap:

```pycon
>>> def after_swap(before, after, lines, ticks=4):
...     s = begin(read(before), {}, text=before + lines)
...     while s.done['main'] < 2:
...         next_instant(s.islands, s.cells, s.done)
...     s = SWAPS[0](s, read(after), False)
...     return [show_value(v) for _ in range(9) for n, v, e in next_instant(s.islands, s.cells, s.done) if n == 'main'][:ticks]
>>> after_swap('(Gpio k :pin 17)\n(ok? k)', '(Gpio k)\n(ok? k)', '\n;; @ 1 k held true')
['true', 'false', 'false', 'false']
>>> after_swap('(Gpio k :pin 17)\n(ok? k)', '(Gpio k)\n(ok? k)', '\n;; @ 1 k held true\n;; @ 6 k held false')
Traceback (most recent call last):
    ...
ValueError: k ist nach dem Swap nicht eingerichtet und liefert nichts mehr
```

Eine Angabe, die dasteht wie das, was ohne sie gilt, etwa `:device :default` oder `:channels 1`, ändert nichts ([[86-devices]]).
An einer Kamera ist das auch ihre Größe ([[DEVICE-35]]); mit `:size [1920 1080]` bleibt sie offen, mit einer anderen nicht:

```pycon
>>> ohne, gleich, kleiner = read('(Camera k) (Camera k :size [1920 1080]) (Camera k :size [640 480])')
>>> opening(ohne, ()) == opening(gleich, ()), opening(ohne, ()) == opening(kleiner, ())
(True, False)
```

## Modell

```python
def opened_again(islands, g, now):
    """At the time of the swap the device disappears and comes back, with the declaration it has now, if that says enough
    (DEVICE-58). The letters of the lines that come later wait meanwhile: what they bring is not held yet, and what the
    device lets go when it disappears again is what it holds then. Only what a line delivers has HEARD behind it."""
    k, later = first_from(SHOW, now), []
    for key in [key for key in islands.letters if key[0] == g]:
        later += [l for l in islands.letters[key] if l.message.tick > k]
        islands.letters[key] = [l for l in islands.letters[key] if l.message.tick <= k]
    up = set_up(islands.heads.devices[g])
    if later and not up:
        raise ValueError(f'{g} ist nach dem Swap nicht eingerichtet und liefert nichts mehr')
    for written_ in (':gone', ':back') if up else (':gone',):
        deliver(islands, ScriptLine(k, None, 'device', g, written_, None))
    later.sort(key=lambda l: (l.message.tick, l.message.n))
    for l, then in zip(later, later[1:] + [None]):
        if (l.port, l.value) == (THERE, False):
            deliver(islands, ScriptLine(l.message.tick, None, 'device', g, ':gone', None))
        elif (l.port in (THERE, HEARD) or then.port == HEARD) and not any(withheld(islands, g, l.port, l.value) for withheld in WITHHELD):
            post_from(islands, g, l.message.tick, l.port, l.value)
```
