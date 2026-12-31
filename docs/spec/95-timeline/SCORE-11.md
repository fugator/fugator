---
type: rule
id: SCORE-11
title: "`score-at`"
status: decided
decisions:
  - "[[ADR-0195]]"
---
# SCORE-11 `score-at`

> `(score-at s k)` ist `(Some c)` mit dem spätesten Clip `c` von `s`, der an `k` gilt, und `(None)`, wenn keiner gilt.

Aus dem Dokument des Pakets ([[ADR-0195]]), wie `anim-at` ([[ANIM-08]]). Wer wissen will, *was* gilt, fragt hiermit; der Clip kommt ganz:

```fuga clean value=[[0|1]|[1|2]|[-9|-9]]
(let [s (score [(clip 1 (seconds 0) :until (Some (seconds 4))) (clip 2 (seconds 2) :until (Some (seconds 3)))])]
  (for-each [k [1 2 5]] (match (score-at s (seconds k)) ((Some c) [c.nr c.what]) (_ [-9 -9]))))
```

```fuga finding=E-TYP-09@1
(score-at (score Int) 3.0)
```

## Modell

```python
score_signature('score-at', [SCORE_A, DURATION], {}, Con(OPTION, (CLIP_A,)))


@form('score-at')
def eval_score_at(node, env, run):
    (s, k), _ = score_values(node, env, run)
    return some_or_none(clips_holding(s, k.units)[-1:])
```
