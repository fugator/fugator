---
type: rule
id: PREV-04
title: "Eine Zelle pro Name"
status: proposed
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
@rule('PREV-04')
def two_start_values(facts):
    first = {}
    for p in facts.notes.get('prevs', []):
        if p.target is None or p.target.binding is None or p.start is None:
            continue
        earlier = first.setdefault(id(p.target.binding), p)
        if text_of(earlier.start) != text_of(p.start):
            yield Finding('W-HINWEIS-02', p.line, f"zwei (prev {p.target.name} …) mit verschiedenen Startwerten; es ist dieselbe Zelle")
```
