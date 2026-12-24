---
type: rule
id: CYCLE-01
title: "Ein Kreis läuft durch `prev`"
status: decided
diagnostic: E-KAUSAL-01
decisions:
  - "[[ADR-0080]]"
---
# CYCLE-01 Ein Kreis läuft durch `prev`

> Ein Kreis im Graph muss durch ein `prev` oder ein `readback` laufen.

Der Wortlaut steht so in [[ADR-0080]] (Karte 2). Davor stand hier der erste Satz von kern 4.1 Nr. 5 (E1, F01), „Ein Kreis im Graph muss durch ein `prev` laufen.“; derselbe Absatz von `kern.md` sagt zuletzt „`readback` zählt für die Kausalität wie `prev` (E10).“ ([[GPU-49]]). Seit [[LET-03]] kann ein Kreis wirklich nur durch ein `readback` laufen.

```fuga finding=E-KAUSAL-01@1
(let [a (+ a 1)]
  a)
```

```fuga finding=E-KAUSAL-01@2
(let [a 1
      b (+ b 1)]
  b)
```

```fuga finding=E-KAUSAL-01@1
(let [a (+ c 1)
      b (* a 2)
      c (- b 1)]
  a)
```

```fuga clean value=1,3,7
(let [a (+ (prev b 0) 1)
      b (* a 2)]
  a)
```

Durch ein `readback` (aus SZ-04 „Rückkopplung“): Das Bild wird dunkler, wenn es im Tick davor hell war, und der Kreis `hell`, `bild`, `m` läuft durch das `readback`:

```fuga clean value=2x1[0.125;0.375],2x1[0.1875;0.5625],2x1[0.15625;0.46875],2x1[0.171875;0.515625] size=2x1
(let [hell (readback m 0.5)
      bild (generate (rel 1.0) (fn [p] (* (- 1.0 hell) p.uv.x)))
      m    (mean bild :else 0.0)]
  bild)
```

Ohne das `readback` läuft derselbe Kreis durch nichts:

```fuga finding=E-KAUSAL-01@1 size=2x1
(let [hell m
      bild (generate (rel 1.0) (fn [p] (* (- 1.0 hell) p.uv.x)))
      m    (mean bild :else 0.0)]
  bild)
```

Ebenso, wo ein Name in seinem eigenen Ausdruck die Größe eines `generate` ist, auch im Körper eines Operators:

```fuga finding=E-KAUSAL-01@1,E-TYP-09@1
(defop z [] -> Float (let [n (+ (generate n 0.0) 1.0)] n))
(z)
```

## Modell

```python
def circles(facts):
    """Groups of bindings that need each other within one tick."""
    needs = {id(b): set() for b in facts.bindings}
    for use in facts.uses:
        if use.owner is not None and use.binding is not None and not use.in_prev:
            needs[id(use.owner)].add(id(use.binding))

    def reaches(start, goal):
        seen, todo = set(), [start]
        while todo:
            for n in needs[todo.pop()]:
                if n == goal:
                    return True
                if n not in seen:
                    seen.add(n)
                    todo.append(n)
        return False

    found, done = [], set()
    for b in facts.bindings:
        if id(b) not in done and reaches(id(b), id(b)):
            group = [o for o in facts.bindings if o is b or (reaches(id(b), id(o)) and reaches(id(o), id(b)))]
            done.update(id(o) for o in group)
            found.append(group)
    return found


@rule('CYCLE-01')
def circle_without_prev(facts):
    for group in circles(facts):
        if any(judged(group, facts) for judged in ELSEWHERE):
            continue
        names = ' -> '.join(b.name for b in group)
        yield Finding('E-KAUSAL-01', min(b.line for b in group), f'Kreis ohne prev oder readback: {names} -> {group[0].name}')
```
