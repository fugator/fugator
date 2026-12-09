---
type: rule
id: EVERY-03
title: "Der Lauf-Zustand"
status: proposed
source: "E14 in `korpus/befunde.md` (Entscheidungen Gruppe NB, 30.11.2026)"
diagnostic: E-REIN-05
---
# EVERY-03 Der Lauf-Zustand

> Der Lauf-Zustand gehört zum umgebenden Kontext.

Der Lauf-Zustand ist, was die Form von einem Tick in den nächsten mitnimmt: ob der Körper schon lief, welchen Wert er zuletzt ergab und, sobald das Modell Zeit kennt, wie viel Zeit seitdem verging (Kasten `tick-dt`). Er ist Zustand wie eine Zelle: E16 Regel 1 nennt den gehaltenen Wert von `every-when` eine Zelle, und kern 3 Nr. 1 zählt `every-when` zu dem, worin eine Zelle entsteht. Der Satz sagt, wem dieser Zustand gehört: dem Kontext, in dem die Form steht. Mit ihm lebt er, und mit ihm friert er ein ([[PREV-03]]).

Ein Zweig, der pausiert, behält den Lauf-Zustand seines `every-when`. Kehrt der Zweig zurück, ist das keine erste Aktivierung: Der Körper läuft erst wieder, wenn `c` wahr ist. Im Beispiel läuft der Zweig in jedem zweiten Tick; der Körper läuft beim ersten Mal (Tick 2) und danach nicht mehr:

```fuga clean value=0,2,0,2,0
(let [t (+ (prev t 0) 1)
      an (not (prev an true))]
  (if an (every-when false t) 0))
```

Ist `c` wahr, läuft der Körper in jedem Tick, in dem der Zweig läuft, und in keinem anderen:

```fuga clean value=0,2,0,4,0
(let [t (+ (prev t 0) 1)
      an (not (prev an true))]
  (if an (every-when true t) 0))
```

Jedes `every-when` hat seinen eigenen Lauf-Zustand, an seinem Ort, wie ein `prev` ohne Namen ([[PREV-02]]):

```fuga clean value=2,3,4
(let [t (+ (prev t 0) 1)]
  (+ (every-when false t) (every-when true t)))
```

Weil der Lauf-Zustand Zustand ist, darf er nicht im Startwert eines `prev` stehen; der Startwert ist ein fauler Ausdruck ohne eigenen Zustand ([[PREV-06]]):

```fuga finding=E-REIN-05@2
(let [a 1]
  (prev a (every-when true 2)))
```

```fuga finding=E-REIN-05@3
(let [a 1]
  (prev a (+ 1
             (every-when true 2))))
```

Außerhalb des Startwerts ist dasselbe erlaubt, auch im Ausdruck, auf den ein `prev` zurückblickt:

```fuga clean value=0,2,2
(let [a (every-when true 2)]
  (prev a 0))
```

```fuga finding=W-ZUSTAND-03@1 value=0,2,2
(prev (every-when true 2) 0)
```

## Modell

```python
@rule('EVERY-03')
def every_when_in_start(facts):
    prevs = facts.notes.get('prevs', [])
    for node in facts.notes.get('every-whens', []):
        if any(in_start_of(node.path, outer) for outer in prevs):
            yield Finding('E-REIN-05', node.line, 'der Startwert hat eigenen Zustand: den Lauf-Zustand eines every-when')
```
