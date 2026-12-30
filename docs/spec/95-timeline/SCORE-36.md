---
type: rule
id: SCORE-36
title: "Partituren vergleicht niemand"
status: decided
decisions:
  - "[[ADR-0195]]"
---
# SCORE-36 Partituren vergleicht niemand

> Eine Partitur hat kein `=`.

Aus der Durchsicht des Dokuments ([[ADR-0195]]), wie eine Animation, an der das Paket es offenließ ([[ANIM-01]]). Zu ihr gehören der Stand und die nächste Nummer, die niemand sieht; zwei, die gleich aussehen, wären dann verschieden.

```fuga finding=E-TYP-12@1
(= (score Int) (score Int))
```

Was man sieht, vergleicht man an den Clips:

```fuga clean value=true
(let [a (score [(clip 1 (seconds 0))])
      b (edit a [(Insert (clip 2 (seconds 1))) (Remove 1)])]
  (= (clips a) (clips b)))
```

`changed?` vergleicht Bits und braucht kein `=` ([[STATE-06]]). An einer Mitschrift ist es in jedem Tick wahr, denn ihr Stand rückt vor; auch hier fragt man die Clips:

```fuga clean value=[false|false],[true|false],[true|true],[true|false]
(let [n   (+ (prev n -1) 1)
      log (record (prev log (score Int)) (seconds n) (if (< n 2) 1 2))]
  [(changed? log) (changed? (clips log))])
```

## Modell

```python
def equality_of_the_score(whole, node, t):
    """A score has no =; a clip and an edit have one where what they hold has one (SCORE-37)."""
    if whole.name == SCORE and whole.args:
        return False
    if whole.name not in (CLIP, EDIT) or not whole.args:
        return None
    what = seen(whole.args[0], t)
    answer = True if isinstance(what, Var) else has_equality(what, node, t)
    return ONLY_LIBRARY if answer is None else answer


EQUALITY[:] = [equality_of_the_score, *EQUALITY]         # before the one that says of a record of the library that only it knows
```
