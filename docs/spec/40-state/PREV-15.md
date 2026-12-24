---
type: rule
id: PREV-15
title: "`:reset` an einem `prev`"
status: decided
decisions:
  - "[[ADR-0113]]"
---
# PREV-15 `:reset` an einem `prev`

> `(prev x start :reset c)` ist `(if c start (prev x start))`.

Satz N40 zu P12 ([[ADR-0113]]), wörtlich aus der Tabelle in `kern.md` 1.2. Ein Zähler, der in Tick 4 von vorn beginnt:

```fuga clean value=1,2,3,1,2,3
(let [t (+ (prev t 0) 1)
      n (+ (prev n 0 :reset (= t 4)) 1)]
  n)
```

Es ist kein Neubeginn der Zelle: Nur dieser Leser bekommt den Startwert, und ein zweites `prev` auf denselben Namen liest weiter den vorigen Wert:

```fuga clean value=[1|0],[2|1],[3|2],[1|3],[2|1]
(let [t (+ (prev t 0) 1)
      n (+ (prev n 0 :reset (= t 4)) 1)]
  [n (prev n 0)])
```

`start` und `(prev x start)` sind Zweige eines `if`; der Startwert steht deshalb zweimal im umgeschriebenen Baum, und ein Fehler in ihm wird an beiden Stellen gemeldet, in derselben Zeile:

```fuga finding=E-NAME-01@2,E-NAME-01@2
(let [t 1
      a (prev t b :reset true)
      b 0]
  a)
```

Die Bedingung ist die eines `if`, ein `Bool` ([[IF-04]]):

```fuga finding=E-TYP-09@2
(let [t (+ (prev t 0) 1)]
  (prev t 0 :reset t))
```

Ein `prev` ohne Namen hält seinen Wert selbst ([[PREV-05]]) und steht in dem Tick, in dem `c` wahr ist, in der Pause wie jeder Zweig, der nicht läuft: In Tick 4 liest es den Wert aus Tick 2.

```fuga finding=W-ZUSTAND-03@2 value=0,10,0,20,40,50
(let [t (+ (prev t 0) 1)]
  (prev (* t 10) 0 :reset (= t 3)))
```

Mit einem Namen davor liest es den aus Tick 3:

```fuga clean value=0,10,0,30,40,50
(let [t (+ (prev t 0) 1)
      z (* t 10)]
  (prev z 0 :reset (= t 3)))
```

Die Bedingung darf ein Control lesen, wie jeder Ausdruck von `main`:

```fuga clean value=1,2,1,1
(Control neu :default false)
(let [n (+ (prev n 0 :reset (control neu)) 1)]
  n)
;; @ 2 neu true
```

In einem `fn` ist es Zustand ([[FN-02]]):

```fuga finding=E-REIN-01@1
(let [f (fn [x] (prev x 0 :reset true))]
  (f 1))
```

Liegt ein Bild in der Zelle, beginnt es neu:

```fuga clean value=2x1[1.0;1.0],2x1[2.0;2.0],2x1[1.0;1.0] size=2x1
(let [t (+ (prev t 0) 1)
      s (+ (prev s (generate (rel 1.0) (fn [p] 0.0)) :reset (= t 3)) 1.0)]
  s)
```

## Modell

```python
def reset_reader(node, around=None):
    """(prev x start :reset c) as (if c start (prev x start)); None where it is written otherwise."""
    if len(node.items) != 5 or text_of(node.items[3]) != ':reset':
        return None
    look, x, start, _, c = node.items
    return Seq('(', (Atom('if', node.line, node.path), c, start, Seq('(', (look, x, start), node.line, node.path)), node.line, node.path)


REWRITES['prev'] = reset_reader
```
