---
type: rule
id: STATE-17
title: "Hinweis: eine Kante von Hand"
status: decided
diagnostic: W-HINWEIS-21
decisions:
  - "[[ADR-0113]]"
---
# STATE-17 Hinweis: eine Kante von Hand

> Stehen in einem `and` ein Ausdruck h und ein `(not g)`, und wird der eine aus dem anderen, wenn man Namen `x` durch `(prev x s)` ersetzt, mit einem `s`, das nicht `x` ist, gibt `check` den Hinweis `W-HINWEIS-21`.

Satz N17 zu W3 ([[ADR-0113]]), aus B1 Regel 4: „Für von Hand geschriebene Kanten mit festem Startwert gibt es einen Lint.“ „Der eine aus dem anderen“ meint h und g, nicht h und `(not g)`: Aus `c` wird `(prev c false)`, oder umgekehrt. Mit einem festen Startwert feuert die Kante beim ersten Mal, wenn die Bedingung schon gilt. Der Hinweis nennt `rising`, `falling` und `became?` und den Ort: neben der Bindung des Namens, denn in einem Zweig liest `(prev c false)` den vorigen äußeren Tick ([[EVERY-04]]), `(rising c)` den vorigen Lauf des Zweigs.

```fuga finding=W-HINWEIS-21@2 value=false,false,true,false
(let [t (+ (prev t 0) 1)
      c (< 2 t) k (and c (not (prev c false)))]
  k)
```

Ist der Startwert der Name selbst, gibt es keinen Hinweis; diese Schreibweise feuert nie bei der Entstehung:

```fuga clean value=false,false,true,false
(let [t (+ (prev t 0) 1)
      c (< 2 t)]
  (and c (not (prev c c))))
```

Der Hinweis hängt am Text, nicht am Wert. Hier feuert die Kante im ersten Tick:

```fuga finding=W-HINWEIS-21@3 value=true,false,false
(let [t (+ (prev t 0) 1)
      c (< 0 t)]
  (and c (not (prev c false))))
```

Der Name darf in einem größeren Ausdruck stehen, und die Reihenfolge im `and` zählt nicht; zwischen beiden darf mehr stehen:

```fuga finding=W-HINWEIS-21@3 value=false,false,true,false
(defenum Farbe (Nass) (Trocken))
(let [t (+ (prev t 0) 1) ph (if (< t 3) (Nass) (Trocken))]
  (and (not (is (prev ph (Nass)) Trocken)) true (is ph Trocken)))
```

Umgekehrt, für `falling`: Aus g wird h.

```fuga finding=W-HINWEIS-21@3 value=false,false,true,false
(let [t (+ (prev t 0) 1)
      c (< t 3)]
  (and (prev c false) (not c)))
```

Im Körper eines `every-when` feuert die Kante von Hand hier nie, denn `c` war schon im vorigen Tick wahr; `(rising c)` an derselben Stelle feuert im Lauf von Tick 4:

```fuga finding=W-HINWEIS-21@4 value=false,false,false,false,false,false,false,false
(let [t (+ (prev t 0) 1)
      c (< 2 t)
      d (= 0 (mod t 4))]
  (every-when d (and c (not (prev c false)))))
```

```fuga clean value=false,false,false,true,true,true,true,false
(let [t (+ (prev t 0) 1)
      c (< 2 t)
      d (= 0 (mod t 4))]
  (every-when d (rising c)))
```

Kein Hinweis, wo nichts ersetzt ist, wo etwas anderes abweicht, und an einem Feld, denn `p.an` ist kein Name:

```fuga clean value=false
(let [c true]
  (and c (not c)))
```

```fuga clean value=true,false
(let [c true d true]
  (and d (not (prev c false))))
```

```fuga clean value=true,false
(defrecord Punkt (an Bool))
(let [p (Punkt :an true)]
  (and p.an (not (prev p.an false))))
```

Auch hier nicht, denn `pi` ist ein eigener Name und `x/pi` einer der Bibliothek ([[MOD-21]]):

```fuga clean value=false,false,false
(use core :as x)
(let [t (+ (prev t 0.0) 1.0) pi (+ t 1.0)]
  (and (> (* t pi) 3.0) (not (> (* (prev t 0.0) x/pi) 3.0))))
```

Wo ein `and` oder ein `not` des Programms den Namen trägt, meint er nicht das der Sprache:

```fuga clean value=false,true
(defop and [(a Bool) (b Bool)] -> Bool (not b))
(let [c true]
  (and c (not (prev c false))))
```

```fuga clean value=false,true
(defop not [(a Bool)] -> Bool a)
(let [c true]
  (and c (not (prev c false))))
```

## Modell

```python
def looks_back(a, b):
    """Is a name x of a a (prev x s) in b, with an s that is neither x nor a hole? None where b differs from a in anything else."""
    if as_code(a) == as_code(b):
        return False
    if is_name(a):
        back = is_call(b) and [as_code(i) for i in b.items[:2]] == ['prev', as_code(a)] and len(b.items) == 3
        return True if back and as_code(b.items[2]) not in (as_code(a), '_') else None
    if isinstance(a, Seq) and isinstance(b, Seq) and a.open == b.open and len(a.items) == len(b.items):
        found = [looks_back(x, y) for x, y in zip(a.items, b.items)]
        return None if None in found else any(found)
    return None


def edge(a, b):
    """Does one of the two become the other (STATE-17)?"""
    return bool(looks_back(a, b) or looks_back(b, a))


@rule('STATE-17')
def edges_by_hand(facts):
    for node in calls_of(facts, lambda head: head == 'and'):
        negated = [e.items[1] for e in node.items[1:] if is_call(e) and built_in(e, facts) == 'not' and len(e.items) == 2]
        if any(edge(h, g) for h in node.items[1:] for g in negated):
            yield Finding('W-HINWEIS-21', node.line, 'eine Kante von Hand mit festem Startwert feuert auch beim ersten Mal; '
                          'nimm rising, falling oder became? neben der Bindung des Namens, und (or (entered?) …), wo die Entstehung zählen soll')
```
