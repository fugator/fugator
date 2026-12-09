---
type: rule
id: EVERY-03
title: "Der Lauf-Zustand"
status: proposed
source: "E14 in `korpus/befunde.md` (Entscheidungen Gruppe NB, 30.11.2026)"
decisions:
  - "[[ADR-0029]]"
diagnostic: E-REIN-05
---
# EVERY-03 Der Lauf-Zustand

> Der Lauf-Zustand gehört zum umgebenden Kontext;

So beginnt der Satz in E14. Sein zweiter Teil, "`reset-when` außen lässt den Körper im nächsten Tick laufen", spricht über das Zusammenspiel mit `reset-when`. Er war die Frage [[NR-18]]; an seine Stelle tritt [[EVERY-06]] ([[ADR-0029]]), nach dem der Körper schon im Tick des Resets läuft.

Der Lauf-Zustand ist, was die Form von einem Tick in den nächsten mitnimmt: ob der Körper schon lief, welchen Wert er zuletzt ergab und, sobald das Modell Zeit kennt, wie viel Zeit seitdem verging (Kasten `tick-dt`). Er ist Zustand wie eine Zelle: E16 Regel 1 nennt den gehaltenen Wert von `every-when` eine Zelle, und kern 3 Nr. 1 zählt `every-when` zu dem, worin eine Zelle entsteht. Der Satz sagt, wem dieser Zustand gehört: dem Kontext, in dem die Form steht. Mit ihm lebt er, und mit ihm friert er ein ([[PREV-03]]). Was das für einen Zweig heißt, der zurückkehrt, sagt [[EVERY-05]].

Jedes `every-when` hat seinen eigenen Lauf-Zustand, an seinem Ort, wie ein `prev` ohne Namen ([[PREV-02]]):

```fuga clean value=2,3,4
(let [t (+ (prev t 0) 1)]
  (+ (every-when false t) (every-when true t)))
```

Ein Startwert ist ein fauler Ausdruck ohne eigenen Zustand ([[PREV-06]]) und damit kein Kontext, dem ein Lauf-Zustand gehören könnte. Ein `every-when` darin ist deshalb ein Fehler, mit derselben Meldung, die PREV-06 für ein `prev` im Startwert gibt:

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
