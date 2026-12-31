---
type: rule
id: SCORE-08
title: "`clips`"
status: decided
decisions:
  - "[[ADR-0195]]"
---
# SCORE-08 `clips`

> `(clips s)` ist die Liste der Clips von `s`, geordnet nach `at` und bei gleichem `at` nach `nr`.

Aus dem Dokument des Pakets ([[ADR-0195]]).

```fuga clean value=[2|1|3]
(for-each [c (clips (score [(clip 1 (seconds 3)) (clip 2 (seconds 0)) (clip 3 (seconds 3))]))] c.what)
```

Was `edit` später einlegt, steht, wo seine Zeit es hinstellt, und bei gleicher Zeit hinter dem, was schon da lag:

```fuga clean value=[2|4|1|3|5]
(let [s (score [(clip 1 (seconds 3)) (clip 2 (seconds 0)) (clip 3 (seconds 3))])
      t (edit s [(Insert (clip 4 (seconds 1))) (Insert (clip 5 (seconds 3)))])]
  (for-each [c (clips t)] c.what))
```

## Modell

```python
score_signature('clips', [SCORE_A], {}, list_type(CLIP_A))


@form('clips')
def eval_clips(node, env, run):
    (s,), _ = score_values(node, env, run)
    return Items(s.clips)
```
