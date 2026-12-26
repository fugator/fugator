---
type: rule
id: STEREO-47
title: "Ein Ton an einer Stelle"
status: decided
decisions:
  - "[[ADR-0161]]"
---
# STEREO-47 Ein Ton an einer Stelle

> `(pan x p)` legt ein `Audio` `x` an die Stelle `p`, eine `Float`: −1.0 ist ganz links, 0.0 die Mitte, 1.0 ganz rechts; das Ergebnis ist ein `Audio`.

Satz N47 zu Karte 4 ([[ADR-0161]]). Der Tropfen klingt halb rechts; hinter seiner Stelle steht in Klammern, wohin er gelegt ist:

```fuga clean value=() effects=Ton[tropfen@1.0(0.5)]->boxen
(Sound tropfen :file "tropfen.wav")
(AudioOut boxen)
(output boxen (pan (audio tropfen (seconds 1.0)) 0.5))
;; @ 0 tropfen (Sound :duration 1.5)
```

Ein `Audio` bleibt, was es ist, auch durch einen Operator und in einer Island ohne Sample-Takt:

```fuga clean value=Ton[tropfen@0.0(-1.0)]
(Sound tropfen :file "tropfen.wav")
(AudioOut boxen)
(defop links [(x Audio)] -> Audio (pan x -1.0))
(links (audio tropfen))
;; @ 0 tropfen (Sound :duration 1.5)
```

```fuga clean value=1
(Sound tropfen :file "tropfen.wav")
(AudioOut boxen)
(defisland bild :tick 60
  (output boxen (pan (audio tropfen) -1.0)))
1
```

Ein Sample ist außerhalb des Sample-Takts nichts, was man legen kann ([[STEREO-60]]), und eine Stelle ist eine Zahl:

```fuga finding=E-TYP-09@1
(pan 0.5 0.0)
```

```fuga finding=E-TYP-09@2
(AudioOut boxen)
(output boxen (pan 0.5 0.0))
```

```fuga finding=E-TYP-09@1
(pan (stereo 0.5 0.5) 0.0)
```

```fuga finding=E-TYP-09@1
(pan "tropfen" 0.0)
```

```fuga finding=E-TYP-09@3
(Sound tropfen :file "tropfen.wav")
(AudioOut boxen)
(pan (audio tropfen) "links")
;; @ 0 tropfen (Sound :duration 1.5)
```

```fuga finding=E-TYP-09@1
(pan (silence) (silence))
```

```fuga finding=E-AUFRUF-01@1
(pan (silence) 0.5 1.0)
```

```fuga finding=E-AUFRUF-01@3
(Sound tropfen :file "tropfen.wav")
(AudioOut boxen)
(pan (audio tropfen))
;; @ 0 tropfen (Sound :duration 1.5)
```

Eine Zahl ohne Punkt ist hier eine `Float` ([[NUM-08]]), und was `x` ist, darf erst der Aufruf festlegen:

```fuga clean value=Ton[tropfen@0.0(1.0)]
(Sound tropfen :file "tropfen.wav")
(AudioOut boxen)
(let [rechts (fn [x] (pan x 1))] (rechts (audio tropfen)))
;; @ 0 tropfen (Sound :duration 1.5)
```

## Modell

```python
library_calls('pan')


def pan_takes(k, typ):
    """What pan takes: a sound or a sample, and a place, which type_pan holds against Float."""
    return numeric(typ) or typ in (AUDIO, SAMPLE)


@typer('pan')
def type_pan(node, t):
    """An Audio stays an Audio; in an island on the sample clock a Float or a Stereo becomes a Stereo (STEREO-60)."""
    def typed(args):
        got, clocks = seen(args[0], t), clocks_at(node, t.facts)
        gives = SAMPLE if clocks == {'sample'} else AUDIO if clocks == {None} else got if got in (AUDIO, ANY) else SAMPLE
        t.expect(FLOAT, args[1], argument(node, 1), 'die Stelle an pan')
        if 'block' in clocks:
            leave_open(t.facts, 'sound-types', f'pan in Zeile {node.line}')
            return ANY
        if wrong_ones(args[:1], node, t, pan_takes):
            return gives
        if ('sample' if got == AUDIO else None) in clocks:
            t.report('E-TYP-09', t.origin(argument(node, 0)).line, 'pan legt im Sample-Takt ein Sample an seine Stelle und sonst ein Audio')
        elif got not in (AUDIO, SAMPLE):
            t.expect(FLOAT, args[0], argument(node, 0), 'pan')
        return gives

    def placed(args):
        if clocks_at(node, t.facts) == {None} and plain(seen(args[0], t)):
            unify(AUDIO, args[0], t.trail)    # a hole or a raise there is a sound (FIND-17)
        return waiting_type(node, t, args, lambda: typed(args), pan_takes)
    return library_typed('pan', node, t, 2, 2, placed)


@form('pan')
def eval_pan(node, env, run):
    x, p = library_values(node, env, run)
    if isinstance(x, Audio):
        return Audio(tuple(replace(v, places=v.places + (on_the_line(p),)) for v in x.voices))          # STEREO-52
    return side_by_side(components(x) or (x,), factors(len(components(x) or (x,)), p))                  # STEREO-60
```
