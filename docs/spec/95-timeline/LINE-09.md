---
type: rule
id: LINE-09
title: "Der Wert einer Spur"
status: decided
decisions:
  - "[[ADR-0145]]"
---
# LINE-09 Der Wert einer Spur

> `(track t.s k)` ist der Wert der Spur `s` der `Timeline` `t` an der Stelle `k`, einer `Duration`.

Aus T5 des Pakets ([[ADR-0145]], Karte 4). `track` hat keinen Zustand und liest nichts: Dieselbe Stelle gibt denselben Wert, auch rückwärts und an zwei Stellen in einem Tick.

```fuga clean value=[0.25|0.0|0.75]
(Timeline stueck (Track wind (Key 0:00 0.0) (Key 0:20 1.0)))
[(track stueck.wind (seconds 5.0)) (track stueck.wind (seconds 0.0)) (track stueck.wind (seconds 15.0))]
```

```fuga finding=E-TYP-09@2
(Timeline stueck (Track wind (Key 0:00 0.0)))
(track stueck.wind 5.0)
```

```fuga finding=E-AUFRUF-01@2
(Timeline stueck (Track wind (Key 0:00 0.0)))
(track stueck.wind (seconds 5.0) :ease :out)
```

Darum darf es auch stehen, wo umgebungsfrei verlangt ist ([[PORT-22]]), und in einem Operator:

```fuga clean value=0.25,1.0
(Timeline stueck (Track wind (Key 0:00 0.0) (Key 0:20 1.0)))
(defop wind [(k Duration)] -> Float (track stueck.wind k))
(defisland a :tick 60 :out [(w Float :init (wind (seconds 5.0)))] (send 1.0 -> w))
(port a w)
```

Ebenso hinter dem `:else` eines `Stored` ([[STORE-16]]), nach [[LINE-12]] auf halbem Weg zwischen den zwei `Key`:

```fuga clean value=1.5
(Timeline stueck (Track wind (Key 0:00 1.0) (Key 0:01 2.0)))
(Stored c :type Float :else (track stueck.wind (seconds 0.5)))
(stored c)
```

Neben einem `let` desselben Namens meint `track` die `Timeline` ([[MOD-14]]):

```fuga clean value=0.5
(Timeline stueck (Track wind (Key 0:00 0.5)))
(let [stueck 1] (track stueck.wind (seconds 0.0)))
```

Was in der `Timeline` steht, ist ein Eingang der Form, die sie liest ([[INCR-09]]): Verschiebt jemand im laufenden Programm einen Wert, rechnet sie neu:

```pycon
>>> text = '''(Timeline stueck (Track wind (Key 0:00 0.5)))
... (sum [(track stueck.wind (seconds 1.0))])
... ;; === swap 2
... (Timeline stueck (Track wind (Key 0:00 0.75)))
... (sum [(track stueck.wind (seconds 1.0))])'''
>>> report(text)
L S L S  (sum [(track stueck.wind (seconds 1.0))])
L S L S  [(track stueck.wind (seconds 1.0))]
>>> both_runs(text)
([(0.5, []), (0.5, []), (0.75, []), (0.75, [])], [(0.5, []), (0.5, []), (0.75, []), (0.75, [])])
```

Ebenso rechnet sie, wo `main` allein läuft ([[TICK-01]]):

```pycon
>>> tick(read('(Timeline stueck (Track wind (Key 0:00 0.5)))\n(track stueck.wind (seconds 0.0))'), {})[0]
0.5
```

Ein Wert, der scheitert, fehlt nur an den Stellen, die ihn brauchen ([[FAIL-02]]); hier bis vor den dritten `Key`. `check` nennt, was dann stehen bleibt ([[FAIL-37]]):

```fuga finding=W-HINWEIS-30@3 effects=9.0->q,9.0->q,9.0->q,9.0->q,9.0->q;2.0->p,9.0->q;3.0->p
(Timeline stueck
  (Track licht (Key 0:00 9.0))
  (Track wind (Key 0:00 0.0) (Key 0:01 (raise "leer")) (Key 0:02 2.0) (Key 0:03 4.0)))
(let [s (+ (prev s -0.5) 0.5)]
  (send (track stueck.licht (seconds s)) -> q)
  (send (track stueck.wind (seconds s)) -> p))
```

```pycon
>>> p = '(Timeline t (Track a (Key 0:00 9.0)) (Track b (Key 0:00 (raise "leer"))))\n(do (send (track t.a (seconds 0.0)) -> q) (send (track t.b (seconds 0.0)) -> p))'
>>> [f.text for f in fails_unseen(gather(read(p)))]
['hier kann etwas scheitern (raise in Zeile 1); dann bleibt ohne neuen Wert: die Wirkung an p']
```

Rechnet der Prüfer eine Stelle, wie für eine Lampe ([[FALLBACK-15]]), gilt am `Key` ein falsch geschriebener Operator wie ein Loch ([[FIND-12]]):

```fuga finding=E-FORM-03@1
(defop halb [x] -> Float (* 0.5 x))
(Timeline stueck (Track licht (Key 0:00 (halb 1.0))))
(DmxOut buehne :universe 1 :in [(nebel Float :at 40 :fallback [(value (track stueck.licht (seconds 0.0)))])])
```

## Modell

```python
def type_of_track_read(node, t):
    """The type of the values of the Track; which of two is meant nothing says, and only that is reported (TYPE-36)."""
    tracks = tracks_named(node, t.facts)
    return track_type(tracks[0], t) if len(tracks) == 1 else ANY


TYPERS['track'] = track_typed(type_of_track_read)


@form('track')
def eval_track(node, env, run):
    k = evaluate(node.items[2], env, run).units
    track = track_of(timeline_read(node, run), named_in(node)[1])
    if fns_in(track):                                     # LINE-43
        layers = [(shares, lambda n=n, t=t: from_a_clip(node, n, t, env, run)) for n, _, t, shares in clips_at(pieces_in(track, 'Clip'), k)]
        return laid_in_turn(layers, evaluate(node.items[4], env, run), node, env, run)
    return track_value(track_read(node, run), k, node, run)


def key_value(key, node, run):
    """What stands at a Key, with the definitions of the program; it hangs on nothing else (LINE-08)."""
    islands = run.island and run.island.islands           # none where main runs alone (TICK-01) or no island computes (STORE-16)
    trees = islands.trees if islands else run.types[('Timeline', named_in(node)[0])][1]
    return evaluate(key.args[1], bind_holes(run, defined_env(trees)), Run({}, {}, types=run.types, island=run.island, size=run.size))
```
