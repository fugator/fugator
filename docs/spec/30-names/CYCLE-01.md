---
type: rule
id: CYCLE-01
title: "Ein Kreis läuft durch `prev`"
status: decided
source: "kern 4.1 Nr. 5 (E1, F01)"
diagnostic: E-KAUSAL-01
---
# CYCLE-01 Ein Kreis läuft durch `prev`

> Ein Kreis im Graph muss durch ein `prev` laufen.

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
        yield Finding('E-KAUSAL-01', min(b.line for b in group), f'Kreis ohne prev: {names} -> {group[0].name}')
```
