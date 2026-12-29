---
type: rule
id: PREV-04
title: "Eine Zelle pro Name"
status: decided
decisions:
  - "[[ADR-0002]]"
source: "kern 4.1 Nr. 3 (E5, F13)"
diagnostic: W-HINWEIS-02
---
# PREV-04 Eine Zelle pro Name

> Es gibt eine Zelle pro Name. Verschiedene Startwerte pro Leser sind erlaubt, `check` gibt einen Hinweis.

Welcher Startwert gilt, entscheidet, welcher Leser zuerst läuft:

```fuga finding=W-HINWEIS-02@2 value=1,0,1
(let [gate (not (prev gate false))
      lvl (if gate (+ (prev lvl 0) 1) (- (prev lvl 10) 1))]
  lvl)
```

```fuga finding=W-HINWEIS-02@2 value=9,10,9
(let [gate (not (prev gate true))
      lvl (if gate (+ (prev lvl 0) 1) (- (prev lvl 10) 1))]
  lvl)
```

Gleich geschriebene Startwerte geben keinen Hinweis, verschieden geschriebene immer, auch wenn sie dasselbe ergeben:

```fuga clean value=1,0,1
(let [gate (not (prev gate false))
      lvl (if gate (+ (prev lvl (+ 0 0)) 1) (- (prev lvl (+ 0 0)) 1))]
  lvl)
```

```fuga finding=W-HINWEIS-02@2 value=1,0,1
(let [gate (not (prev gate false))
      lvl (if gate (+ (prev lvl 0) 1) (- (prev lvl (+ 0 0)) 1))]
  lvl)
```

`pi` und `x/pi` sind verschieden geschrieben, und hier ist `pi` ein eigener Name ([[MOD-21]]):

```fuga finding=W-HINWEIS-02@3 value=8.141592979431152
(use core :as x)
(let [pi 5.0
      n (+ (prev n pi) (prev n x/pi))]
  n)
```

Ebenso, wo der Name für eine Funktion steht ([[LIB-63]]):

```fuga finding=W-HINWEIS-02@4 value=10
(use core :as x)
(let [max (fn [a b] 7)
      n (+ (prev n (fold 0 [1 3] max))
           (prev n (fold 0 [1 3] x/max)))]
  n)
```

Zwei Namen an verschiedenen Orten sind zwei Zellen und geben keinen Hinweis:

```fuga clean value=11
(+ (let [n 1] (prev n 1))
   (let [n 1] (prev n 10)))
```

## Modell

```python
def may_be_the_same(a, b):
    """Do these two parts read the same, or may they once the holes in them are filled (FIND-17)?"""
    if isinstance(a, Seq) and isinstance(b, Seq):
        return a.open == b.open and len(a.items) == len(b.items) and all(map(may_be_the_same, a.items, b.items))
    return is_blank(a) or is_blank(b) or as_code(a) == as_code(b)


@rule('PREV-04')
def two_start_values(facts):
    """Each start value that is another than the first, whatever comes into the holes; of those that may still be the first one, each
    that is another than one before it, for the first is one of the two at most (FIND-17)."""
    cells = {}
    for p in facts.notes.get('prevs', []):
        if p.target is None or p.target.binding is None or p.start is None:
            continue
        same = cells.setdefault(id(p.target.binding), [])
        if all(may_be_the_same(start, p.start) for start in same):
            same.append(p.start)
        else:
            yield Finding('W-HINWEIS-02', p.line, f"zwei (prev {p.target.name} …) mit verschiedenen Startwerten; es ist dieselbe Zelle")
```
