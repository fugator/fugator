---
type: rule
id: STATE-24
title: "`smooth`"
status: decided
decisions:
  - "[[ADR-0113]]"
---
# STATE-24 `smooth`

> `(smooth x t)` ist `(lerp y x w)`, mit y dem Ergebnis der vorigen Aktivierung und w gleich `(- 1.0 (exp (/ (- (seconds tick-dt)) t)))`.

Satz N24, die Antwort A auf Karte 1 ([[ADR-0113]]): t ist eine Zeitkonstante. Nach t Sekunden sind 63 % des Wegs geschafft, nach 3 · t 95 %, nach 4.6 · t 99 %. So rechnet `korpus/08-smooth`.

Springt x im dritten Tick von 1.0 auf 5.0, kommt mit t = 0.1 rund 1.61 heraus und im Tick danach 2.13. Jeder Schritt rundet für sich, wie der Text ihn schreibt ([[NUM-11]], [[NUM-20]]):

```fuga clean value=1.0,1.0,1.6140730381011963,2.1338746547698975
(let [t (+ (prev t 0) 1)]
  (smooth (if (< t 3) 1.0 5.0) 0.1))
```

Das Saallicht in SZ-07 nach dem Sprung von 0.8 auf 0.0, mit t = 0.05, und dasselbe als Operator im Text, einmal mit der Formel und einmal mit dem Gewicht von Hand; 0.28346872 ist w bei 60 Ticks in der Sekunde:

```fuga clean value=0.800000011920929,0.5732250213623047,0.4107336699962616,0.2943035066127777
(let [t (+ (prev t 0) 1)]
  (smooth (if (< t 2) 0.8 0.0) 0.05))
```

```fuga clean value=0.800000011920929,0.5732250213623047,0.4107336699962616,0.2943035066127777
(let [t (+ (prev t 0) 1)
      licht (if (< t 2) 0.8 0.0)
      w (- 1.0 (exp (/ (- (seconds tick-dt)) 0.05)))
      y (lerp (prev y 0.8) licht w)]
  y)
```

```fuga clean value=0.800000011920929,0.5732250213623047,0.4107336699962616,0.2943035066127777
(let [t (+ (prev t 0) 1)
      licht (if (< t 2) 0.8 0.0)
      y (lerp (prev y 0.8) licht 0.28346872)]
  y)
```

Gemischt wird alles, was `Lerp` hat ([[FADE-19]], [[LIB-40]]):

```fuga clean value=2.0
(let [v (smooth (vec2 1.0 2.0) 0.1)]
  v.y)
```

```fuga clean value=1.0,1.6140730381011963,2.1338746547698975
(let [t (+ (prev t 0) 1)
      v (smooth (if (< t 2) (vec2 0.0 1.0) (vec2 0.0 5.0)) 0.1)]
  v.y)
```

Gemischt wird, wie `lerp` es an diesem Typ tut: mit einer eigenen Instanz so, wie das Programm es schreibt, und mit `(derive Lerp …)` Feld für Feld ([[IFACE-28]]). Hier steht im Wert das Gewicht selbst:

```fuga clean value=0.0,0.15351825952529907,0.15351825952529907
(defrecord Stufe (n Float))
(instance Lerp Stufe (lerp [a b w] (Stufe :n w)))
(let [t (+ (prev t 0) 1)
      s (smooth (if (< t 2) (Stufe :n 0.0) (Stufe :n 1.0)) 0.1)]
  s.n)
```

```fuga clean value=1.0,1.6140730381011963,2.1338746547698975
(defrecord L (a Float) (b Float))
(derive Lerp L)
(let [t (+ (prev t 0) 1)
      l (smooth (if (< t 2) (L :a 0.0 :b 1.0) (L :a 1.0 :b 5.0)) 0.1)]
  l.b)
```

In einem `defop`, der `Lerp` für seinen Typ verlangt, gilt der Typ des Aufrufs:

```fuga clean value=1.0,0.15351825952529907
(defrecord Stufe (n Float))
(instance Lerp Stufe (lerp [a b w] (Stufe :n w)))
(defop weich [(x t)] -> t :where [(Lerp t)] (smooth x 0.1))
(let [t (+ (prev t 0) 1)
      s (weich (if (< t 2) (Stufe :n 1.0) (Stufe :n 5.0)))]
  s.n)
```

`tick-dt` ist die Zeit an seinem Ort, im Körper eines `every-when` also die seit dessen letztem Lauf ([[EVERY-07]]), hier zwei Ticks:

```fuga clean value=1.0,1.0,2.1338748931884766,2.1338748931884766,2.946331739425659
(let [t (+ (prev t 0) 1)]
  (every-when (= (mod t 2) 1) (smooth (if (< t 2) 1.0 5.0) 0.1)))
```

Was kein `Lerp` hat, ist `E-TYP-12`:

```fuga finding=E-TYP-12@1
(smooth 3 0.1)
```

```fuga finding=E-TYP-12@1
(smooth true 0.1)
```

```fuga finding=E-TYP-12@4
(defisland ohr :tick 60
  :out [(n Int :init 0)]
  (send 1 -> n))
(smooth (port ohr n) 0.1)
```

Die Zeit ist eine Zahl in Sekunden, keine Dauer, und sie ist Pflicht:

```fuga finding=E-TYP-09@1
(smooth 1.0 (seconds 0.1))
```

```fuga finding=E-AUFRUF-01@1
(smooth 1.0)
```

Über einem Raster nimmt `smooth` das ganze Bild als einen Wert, denn an einem Operator der Bibliothek, der `Lerp` braucht, genügt einem Raster die Instanz seines Texel-Typs ([[FADE-52]]), auch eines mit null Dimensionen wie die mittlere Helligkeit in `32-scopes`:

```fuga clean value=2x1[0.25;0.75],2x1[0.25;0.75] size=2x1
(smooth (generate (rel 1.0) (fn [p] p.uv.x)) 0.5)
```

```fuga clean value=gpu[0.5],gpu[0.5] size=2x1
(smooth (mean (generate (rel 1.0) (fn [p] p.uv.x)) :else 0.0) 0.5)
```

```fuga clean value=2x1[0.25;0.75],2x1[0.25;0.733608067035675],2x1[0.25;0.717753529548645] size=2x1
(let [t (+ (prev t 0) 1)]
  (smooth (generate (rel 1.0) (fn [p] (if (< t 2) p.uv.x 0.25))) 0.5))
```

```fuga clean value=gpu[1.0],gpu[1.6140730381011963] size=2x1
(let [t (+ (prev t 0) 1)]
  (smooth (mean (fill (rel 1.0) (if (< t 2) 1.0 5.0)) :else 0.0) 0.1))
```

```fuga finding=E-TYP-12@1 size=2x1
(smooth (generate (rel 1.0) (fn [p] p.px.x)) 0.5)
```

Ist das Ergebnis der vorigen Aktivierung keine endliche Zahl, ist y das letzte, das es war ([[STATE-43]]); ein NaN im zweiten Tick bleibt also nicht hängen:

```fuga clean value=1.0,NaN,1.0,1.0
(let [t (+ (prev t 0) 1)
      x (if (= t 2) (/ 0.0 0.0) 1.0)]
  (smooth x 0.1))
```

## Modell

Der Typ entscheidet, wie gemischt wird, und welche Instanz das Programm schreibt, steht in `env`; darum bekommt ein Schritt, dessen Signatur ein Interface verlangt, auch `env` (`state_operator` in [[83-state-operators]]).

```python
def covered(dt, t):
    """How much of the way smooth covers in this time, each step a Float: exp as in MATH-12; with a t so small that x is
    -inf the whole of it (MATH-52)."""
    x = apply_operator('/', [apply_operator('-', [seconds(dt)]), t])
    return 1.0 if x == -math.inf else apply_operator('-', [1.0, exactly_rounded(lambda one: e_to(fixed(x, one), one))])


MIXING.append('smooth')


@state_operator(Signature('smooth', [Con('t'), FLOAT], {}, Con('t'), {'t': Con('t')}, [('Lerp', 't')]), 'hält das vorige Ergebnis')
def step_smooth(before, node, run, x, t, env):
    values, (last,) = [x, x, 1.0], before or (None,)                # STATE-25, STATE-26
    if not nothing_held(last) and t > 0.0:                    # a t that is NaN counts as 0.0 (STATE-42)
        values = [from_cell(refilled(last, lambda: x, run)), x, covered(tick_dt(node.path, run), t)]

    def step(typ, values):
        if same_bits(*values[:2]):                                 # STATE-27
            return values[1]
        made = interpolated(typ, *values, node, env, run)
        return over_texels([*values[:2], made], lambda v: v[1] if same_bits(*v[:2]) else v[2], 'smooth')    # STATE-27 at an own instance for a raster
    result = mixed(values, step, node, env, run, 'smooth')
    return result, (into_cell(result, last, run),)
```
