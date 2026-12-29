---
type: rule
id: LINE-53
title: "Keine Spur in sich selbst"
status: decided
decisions:
  - "[[ADR-0195]]"
diagnostic: E-KAUSAL-01
---
# LINE-53 Keine Spur in sich selbst

> Liest der `fn` eines `Clip` die Spur, in der er steht, auch über einen Operator oder eine andere Spur, ist es `E-KAUSAL-01`.

Aus dem Dokument des Pakets ([[ADR-0195]]), wie ein `fn`, der sich selbst aufruft ([[PURE-25]]).

```fuga finding=E-KAUSAL-01@2
(Timeline stueck (Track licht
  (Clip (fn [t] (track stueck.licht t :else 1.0)) 0:00)))
(track stueck.licht (seconds 5.0) :else 0.0)
```

Über einen Operator und im Kreis über eine zweite Spur; dort steht es an beiden:

```fuga finding=E-KAUSAL-01@3
(defop f [(t Duration)] -> Float (track stueck.licht t :else 0.0))
(Timeline stueck (Track licht
  (Clip (fn [t] (f t)) 0:01)))
(f (seconds 2.0))
```

```fuga finding=E-KAUSAL-01@2,E-KAUSAL-01@3
(Timeline stueck
  (Track a (Clip (fn [t] (track stueck.b t :else 0.0)) 0:01))
  (Track b (Clip (fn [t] (track stueck.a t :else 0.0)) 0:01)))
1
```

Eine andere Spur und eine andere `Timeline` darf er lesen; so steht ein Stück in einem Stück. Bei 5 s ist der `Clip` 4 s alt, der im Stück darin 3 s:

```fuga clean value=6.0
(Timeline refrain (Track licht (Clip (fn [t] (seconds t)) 0:01)))
(Timeline stueck (Track licht (Clip (fn [t] (* 2.0 (track refrain.licht t :else 0.0))) 0:01)))
(track stueck.licht (seconds 5.0) :else 0.0)
```

Dieselbe Spur an einer anderen Stelle ist auch sie selbst:

```fuga finding=E-KAUSAL-01@2
(Timeline stueck (Track licht
  (Clip (fn [t] (* 0.5 (track stueck.licht (seconds 0.0) :else 1.0))) 0:01)))
1
```

Die Meldung nennt die Spur:

```pycon
>>> [f.text for f in check_text('''(Timeline stueck (Track licht (Clip (fn [t] (track stueck.licht t :else 0.0)) 0:00)))
... 1''')[0]]
['der fn dieses Clip liest seine eigene Spur licht']
```

## Modell

```python
@rule('LINE-53')
def clip_that_reads_its_track(facts):
    for tree in facts.notes.get('timelines', []):
        for track in named_parts(tree, 'Track'):
            reads = [n.path for n in facts.notes.get('timeline-reads', []) if n.items[0].text in READS_TRACK and track in tracks_named(n, facts)]
            for n, fn in fns_in(track):
                if found_in(fn, reads, facts):
                    yield Finding('E-KAUSAL-01', fn.line, f'der fn dieses Clip liest seine eigene Spur {text_of(track.items[1])}')
```
