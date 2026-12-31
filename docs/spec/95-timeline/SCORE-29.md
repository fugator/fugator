---
type: rule
id: SCORE-29
title: "`edit`"
status: decided
decisions:
  - "[[ADR-0195]]"
---
# SCORE-29 `edit`

> `(edit s es)` ist `s`, nachdem die Griffe der Liste `es` der Reihe nach gewirkt haben.

Karte 4 des Pakets ([[ADR-0195]]). Was die einzelnen Griffe tun, sagen [[SCORE-30]] bis [[SCORE-33]]. Aus 1, 2 und 3 geht die 2, eine 9 kommt bei 1 s dazu, die 1 wird eine 8 bei 4 s, und zwei Griffe treffen nichts:

```fuga clean value=[[3|9]|[2|3]|[0|8]]
(let [s (score [(clip 1 (seconds 0)) (clip 2 (seconds 5)) (clip 3 (seconds 2))])
      e (edit s [(Remove 1) (Insert (clip 9 (seconds 1))) (Replace 0 (clip 8 (seconds 4))) (Remove 77) (Replace 1 (clip 5 (seconds 0)))])]
  (for-each [c (clips e)] [c.nr c.what]))
```

Der Reihe nach: Ändern zwei Griffe denselben Clip, gilt der spätere, und was der erste einlegt, trifft der zweite schon.

```fuga clean value=[7|6]
(let [f (fn [es] (sum (for-each [c (clips (edit (score Int) es))] c.what)))]
  [(f [(Insert (clip 5 (seconds 0))) (Replace 0 (clip 6 (seconds 0))) (Replace 0 (clip 7 (seconds 0)))])
   (f [(Insert (clip 5 (seconds 0))) (Replace 0 (clip 7 (seconds 0))) (Replace 0 (clip 6 (seconds 0)))])])
```

Events nimmt `edit` wie jeder Operator der Bibliothek, der eine Liste nimmt ([[COLL-74]]), in der Folge, in der sie ankommen. So ändert von überall jemand eine laufende Partitur:

```fuga clean value=0,0,0,5,12
(defisland hand :tick 60 :out [(griffe (Events (Edit Int)))]
  (let [i (+ (prev i -1) 1)]
    (when (= i 1) (send (Insert (clip 5 (seconds 0))) -> griffe))
    (when (= i 2) (send (Insert (clip 7 (seconds 0))) -> griffe))))
(defisland abend :tick 60 :in [(griffe (Events (Edit Int)) :from hand)] :out [(summe Int :init 0)]
  (let [s (edit (prev s (score Int)) griffe)]
    (send (sum (for-each [c (clips s)] c.what)) -> summe)))
(port abend summe)
```

Ein Griff gilt damit ab dem Tick, in dem er ankommt, auch an dem Clip, der gerade läuft (Karte 6: „Sofort“). In Tick 2 wird aus der 1, die seit 0 s läuft, eine 4, und ihre Zeit läuft weiter:

```fuga clean value=1.0,2.0,6.0,7.0
(let [n (+ (prev n -1) 1)
      s (edit (prev s (score [(clip 1.0 (seconds 0))])) (if (= n 2) [(Replace 0 (clip 4.0 (seconds 0)))] (list (Edit Float))))]
  (play s (seconds n) (fn [x t] (+ x (seconds t))) :else 0.0))
```

```fuga finding=E-TYP-09@2
(let [s (score [(clip 1 (seconds 0))])
      a (edit s [(Insert (clip true (seconds 0)))])]
  1)
```

```fuga finding=E-TYP-07@1
(edit (score Int) (Remove 0))
```

## Modell

```python
score_signature('edit', [SCORE_A, list_type(Con(EDIT, (CARRIED,)))], {}, SCORE_A)


def edited(score, step):
    """The score after one edit (SCORE-30 to SCORE-33); how far record has written stays (SCORE-35)."""
    if step.name == 'Insert':
        return in_their_order([*score.clips, with_fields(step.payload[0], nr=score.free)], score.free + 1, score.reach)
    n, *new = step.payload
    return in_their_order([with_fields(new[0], nr=n) if new and field_of_clip(c, 'nr') == n else c for c in score.clips
                           if new or field_of_clip(c, 'nr') != n], score.free, score.reach)


@form('edit')
def eval_edit(node, env, run):
    (s, steps), _ = score_values(node, env, run)
    for step in elements(steps, node):
        s = edited(s, step)
    return s
```
