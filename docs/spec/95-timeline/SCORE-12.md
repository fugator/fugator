---
type: rule
id: SCORE-12
title: "`play`"
status: decided
decisions:
  - "[[ADR-0195]]"
---
# SCORE-12 `play`

> `(play s k f :else x)` ist `(f c.what t)` mit dem spätesten Clip `c` von `s`, der an `k` gilt, und t = `k` − `c.at` + `c.from`.

Aus dem Dokument des Pakets ([[ADR-0195]]). Die Funktion steht am `play` und nicht in der Partitur, denn eine Funktion ist Programm und kein Wert ([[FN-05]]). An 5 s ist ein Clip, der bei 2 s mit `:from` 10 s beginnt, 13 s alt:

```fuga clean value=14.0
(play (score [(clip 1.0 (seconds 2) :from (seconds 10))]) (seconds 5) (fn [x t] (+ x (seconds t))) :else 0.0)
```

Ein Abend mit drei Bildern, gespielt an vier Stellen; statt eines `fn` darf der Name eines Operators stehen:

```fuga clean value=[0.25|1.0|0.5|0.0]
(defenum Look (Ruhe) (Welle (tempo Float)) (Blitz))
(defop spiel [(l Look) (t Duration)] -> Float
  (match l ((Ruhe) 0.25) ((Welle tempo) (/ 1.0 (+ 1.0 (* tempo (seconds t))))) ((Blitz) (max 0.0 (- 1.0 (seconds t))))))
(let [s (score [(clip (Ruhe) (seconds 0)) (clip (Welle 0.5) (seconds 1)) (clip (Blitz) (seconds 4))])]
  (for-each [k [0.5 1.0 3.0 6.0]] (play s (seconds k) spiel :else 0.0)))
```

Liegt die Hand über dem Plan, stehen zwei Partituren übereinander. Der Plan darf sich in jedem Tick ändern; was die Hand gelegt hat, bleibt (Karte 5: „Ja, er bleibt“):

```fuga clean value=[2.0|5.0|5.5|4.0]
(let [plan (score [(clip 1.0 (seconds 0.0))])
      hand (score [(clip 5.0 (seconds 2.0) :until (Some (seconds 3.0)))])
      f    (fn [x t] (+ x (seconds t)))]
  (for-each [s [1.0 2.0 2.5 3.0]]
    (play hand (seconds s) f :else (play plan (seconds s) f :else 0.0))))
```

Nur der Clip, dessen Wert eingeht, ruft `f` auf. Hier scheitert `f` an der 7, die unter der 1 liegt, und niemand merkt es:

```fuga clean value=1.0
(play (score [(clip 7.0 (seconds 0)) (clip 1.0 (seconds 1))]) (seconds 2) (fn [x t] (if (= x 7.0) (raise "sieben") x)) :else 0.0)
```

`f` nimmt, was die Clips tragen, und eine `Duration`:

```fuga finding=E-TYP-09@2,E-TYP-09@3,E-TYP-09@4
(let [s (score [(clip 1.0 (seconds 0))])
      a (play s (seconds 1) (fn [x t] (if x 1.0 2.0)) :else 0.0)
      b (play s (seconds 1) (fn [x t] (+ x t)) :else 0.0)
      c (play s 1.0 (fn [x t] x) :else 0.0)]
  1)
```

## Modell

```python
score_signature('play', [SCORE_A, DURATION, fn_type([CARRIED, DURATION], T)], {':else': (T, None)}, T, [('Lerp', 't')])


def type_play(node, t, before=TYPERS['play']):
    """Over rasters play mixes texel by texel what its function gives and what stands behind :else (SCORE-14)."""
    out, (args, options) = before(node, t), call_parts(node) or ((), {})
    fn = bound_expression(args[2], t.facts) if len(args) == 3 and is_name(args[2]) else args[2] if len(args) == 3 else None
    if fn is not None and is_form(fn, 'fn') and fn_parts(fn) and ':else' in options:
        mixed_over_texels(node, [fn_parts(fn)[1][-1], options[':else']], out, t)
    return out


TYPERS['play'] = type_play
ONCE.append('play')


def shares_of(clip, k):
    """The shares of the blends in which a clip of a score is at k (SCORE-15)."""
    ends = end_of_clip(clip)
    left = [(field_of_clip(clip, 'fade-in').units, k - field_of_clip(clip, 'at').units), (field_of_clip(clip, 'fade-out').units, None if ends is None else ends - k)]
    return [share(gone, whole) for whole, gone in left if gone is not None and gone < whole]


@form('play')
def eval_play(node, env, run):
    (s, k, f), options = score_values(node, env, run)
    layers = [(shares_of(c, k.units), lambda c=c: call(f, [field_of_clip(c, 'what'), time_counted(Duration, time_in(c, k.units))], run, node))
              for c in clips_holding(s, k.units)]
    return laid_in_turn(layers, options[':else'], node, env, run)
```
