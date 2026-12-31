---
type: rule
id: SCORE-04
title: "`clip`"
status: decided
decisions:
  - "[[ADR-0195]]"
---
# SCORE-04 `clip`

> `(clip x a)` ist ein Clip mit `what` = `x` und `at` = `a`; `:until`, `:from`, `:fade-in` und `:fade-out` setzen die Felder dieses Namens.

Aus dem Dokument des Pakets ([[ADR-0195]]).

```fuga clean value=[4.0|4.5|1.0|0.25|0.125]
(let [c (clip 5 (seconds 4.0) :fade-out (seconds 0.125) :until (Some (seconds 4.5)) :from (seconds 1.0) :fade-in (seconds 0.25))]
  [(seconds c.at) (match c.until ((Some u) (seconds u)) (_ -1.0)) (seconds c.from) (seconds c.fade-in) (seconds c.fade-out)])
```

Jede Zeit ist eine `Duration`, `:until` eine `Option` davon, und mehr Angaben gibt es nicht:

```fuga finding=E-TYP-09@1,E-TYP-09@2,E-TYP-09@3,E-AUFRUF-01@4,E-AUFRUF-01@5
(let [a (clip 5 4.0)
      b (clip 5 (seconds 4.0) :until (seconds 4.5))
      c (clip 5 (seconds 4.0) :fade-in 0.5)
      d (clip 5 (seconds 4.0) :ease :out)
      e (clip 5)]
  1)
```

Die beiden ersten Argumente sind `x` und `a`, auch wo dort ein Keyword steht ([[DEFOP-25]]); hier trägt der Clip `:from` und beginnt bei 1 s:

```fuga clean value=:from
(let [c (clip :from (seconds 1))] c.what)
```

```fuga clean value=[1.0|2.0]
(let [c (clip :from (seconds 1) :from (seconds 2))] [(seconds c.at) (seconds c.from)])
```

## Modell

```python
score_signature('clip', [CARRIED, DURATION], {':until': (Con(OPTION, (DURATION,)), '(None)'), **{w: (DURATION, '(seconds 0)') for w in (':from', ':fade-in', ':fade-out')}}, CLIP_A)


@form('clip')
def eval_clip(node, env, run):
    (what, begins), options = score_values(node, env, run)
    behind = {':until': Case('None', ()), ':from': Duration(0), ':fade-in': Duration(0), ':fade-out': Duration(0), **options}    # SCORE-05
    return Record(CLIP, (('nr', -1), ('what', what), ('at', begins), *((word[1:], value) for word, value in behind.items())))
```
