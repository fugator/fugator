---
type: rule
id: CUE-24
title: "Wie ein Fader gleitet"
status: decided
decisions:
  - "[[ADR-0170]]"
---
# CUE-24 Wie ein Fader gleitet

> Mit `:fade t` steht ein Fader, den ein `Go` von `a` nach `b` bewegt, s Sekunden danach auf `(lerp a b (/ s t))` und ab `t` Sekunden auf `b`.

Satz N24 zu P1 ([[ADR-0170]]). Gleichmäßig, wie `:slew`; hier von 0.0 nach 0.8 ab `k` = 2, und nach zwölf Ticks von `show` ist es da:

```fuga clean value=0.0,0.0,0.06666667014360428,0.20000000298023224,0.3333333432674408,0.46666666865348816,0.6000000238418579,0.7333333492279053,0.800000011920929,0.800000011920929
(Control w :default 0.0 :range [0 1])
(Cues M (Cue 1 :set {w 0.0}) (Cue 2 :set {w 0.8} :fade 0.1))
(control w)
;; @ 0 (Go M)
;; @ 2 (Go M)
```

Auch eine Zeit, die fast null ist, ist nach einem Tick vorbei:

```fuga clean value=0.0,0.0,1.0,1.0
(Control w :default 0.0 :range [0 1])
(Cues M (Cue 1 :set {w 1.0} :fade (exp -96.0)))
(control w)
;; @ 2 (Go M)
```

`:range` und `:slew` gelten danach, wie für eine Hand (W5): Der Fader stand auf 1.5, also auf der Grenze 1.0 ([[SRC-11]]), und von dort geht der Cue los.

```fuga clean value=0.0,1.0,0.8333333134651184,0.5,0.16666662693023682,0.0,0.0
(Control w :default 0.0 :range [0 1])
(Cues M (Cue 1 :set {w 0.0} :fade 0.05))
(control w)
;; @ 1 w 1.5
;; @ 2 (Go M)
```

Mit einem eigenen `Lerp` rechnet dessen Körper ([[IFACE-28]]):

```fuga clean value=0.0,0.0,1.0,1.0,1.0,1.0
(defrecord Lage (x Float))
(instance Lerp Lage (lerp [a b w] (if (< w 0.5) a b)))
(Control lage :default (Lage :x 0.0))
(Cues M (Cue 1 :set {lage (Lage :x 1.0)} :fade 0.05))
(let [l (control lage)] l.x)
;; @ 0 (Go M)
```

Im Tick des `Go` ist `s` null, und auch da rechnet er. Dieses fängt 0.25 weiter an, und `main` liest es im selben Tick:

```fuga clean value=0.0,0.25,0.7499999403953552,1.2499998807907104,1.0,1.0
(defrecord Lage (x Float))
(instance Lerp Lage (lerp [a b w] (Lage :x (+ a.x w 0.25))))
(Control lage :default (Lage :x 0.0))
(Cues M (Cue 1 :set {lage (Lage :x 1.0)} :fade 0.03333334))
(let [l (control lage)] l.x)
;; @ 1 (Go M)
```

## Modell

```python
def on_its_way(islands, name, blend, k):
    """A fader on its way goes to where it stands in tick k; at its goal the way is over."""
    s, way, trees = seconds_since(k, blend.since), way_between(islands.trees, name), islands.trees
    if s >= blend.lasts or way is None:                   # None: a swap took the Lerp of its type away (CUE-26)
        return by_hand(islands, name, k, blend.goal)
    share = apply_operator('/', [s, blend.lasts])
    if way == ENUM:
        islands.desk.weights[name] = weights_at(blend, share)
    else:
        run = Run({}, {}, types=types_of(trees), island=turn_of(islands, 'show', k, ()))
        value = tried(interpolated, way, blend.start, blend.goal, share, declared_control(islands, name), defined_env(trees), run)
        if not isinstance(value, NoValue) and GUARD['finite'](value):                       # CUE-66
            put(islands, name, k, value)
```
