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
    return is_blank(a) or is_blank(b) or text_of(a) == text_of(b)


@rule('PREV-04')
def two_start_values(facts):
    cells, holes = {}, facts.notes.get('holes', [])
    for p in facts.notes.get('prevs', []):
        if p.target is not None and p.target.binding is not None and p.start is not None:
            cells.setdefault(id(p.target.binding), []).append(p)
    for there in cells.values():
        one = next((k for k, p in enumerate(there) if not any(lies_in(h.path, p.place) for h in holes)), 0)      # one with a hole tells the others nothing
        for k in sorted({max(k, one) for k, p in enumerate(there) if not may_be_the_same(there[one].start, p.start)}):
            yield Finding('W-HINWEIS-02', there[k].line, f"zwei (prev {there[k].target.name} …) mit verschiedenen Startwerten; es ist dieselbe Zelle")
```
