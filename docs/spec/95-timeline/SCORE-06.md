---
type: rule
id: SCORE-06
title: "`score`"
status: decided
decisions:
  - "[[ADR-0195]]"
---
# SCORE-06 `score`

> `(score xs)` ist die Partitur aus den Clips der Liste `xs`; sie bekommen darin die Nummern 0, 1, 2 und so fort in der Folge der Liste.

Aus dem Dokument des Pakets ([[ADR-0195]]). In der Folge der Liste, nicht in der der Zeit; eine Nummer, die ein Clip schon trägt, gilt nicht weiter:

```fuga clean value=[[1|8]|[0|7]]
(let [c (clip 7 (seconds 5))
      s (score [(with c :nr 9) (clip 8 (seconds 1))])]
  (for-each [c (clips s)] [c.nr c.what]))
```

So wird auch ein Plan zu einer Partitur, den ein Programm rechnet:

```fuga clean value=[0.0|2.0|4.0]
(let [plan (score (for-each [n (range 3)] (clip n (seconds (* 2 n)))))]
  (for-each [c (clips plan)] (seconds c.at)))
```

```fuga finding=E-TYP-09@1,E-TYP-07@2
(let [a (score [1 2])
      b (score (clip 1 (seconds 0)))]
  1)
```

Schickt sie das Drehbuch an einen Port, trägt jeder Clip, was der Port nennt, sonst hält das Modell an ([[PORT-17]]):

```fuga clean value=0,0,2
(defisland a :tick 60 :in [(s (Score Int) :init (score Int))] :out [(n Int :init 0)]
  (send (count (clips s)) -> n))
(port a n)
;; @ 1 a s (score [(clip 1 (seconds 0)) (clip 2 (seconds 0))])
```

```fuga clean open=signatures ticks=2
(defisland a :tick 60 :in [(s (Score Int) :init (score Int))] :out [(n Int :init 0)]
  (send (count (clips s)) -> n))
(port a n)
;; @ 1 a s (score [(clip 1.0 (seconds 0))])
```

## Modell

```python
def scan_score(node, scope, owner, facts):
    if len(node.items) == 2 and written_as_type(node.items[1], scope, owner, facts):
        facts.note('types-written', node.items[1].path)               # SCORE-07
    else:
        scan_arguments(node, scope, owner, facts)


score_signature('score', [list_type(CLIP_A)], {}, SCORE_A)
SCANNERS['score'], type_of_clips = scan_score, TYPERS['score']


@typer('score')
def type_score(node, t):
    if len(node.items) == 2 and written_type_arg(node.items[1], t):
        return Con(SCORE, (type_from(node.items[1], t),))
    return type_of_clips(node, t)


@form('score')
def eval_score(node, env, run):
    if written(node.items[1].path) not in run.types:
        return Score((), 0)                              # a type, as at (list Int) (COLL-05)
    clips = elements(evaluate(node.items[1], env, run), node)
    return in_their_order([with_fields(c, nr=n) for n, c in enumerate(clips)], len(clips), None)


HOLDS[SCORE] = lambda value, args, holds: isinstance(value, Score) and every_of(holds(field_of_clip(c, 'what'), args[0]) for c in value.clips)
```
