---
type: rule
id: FAIL-40
title: "Hinweis: `:hold` vor einem Port für Events"
status: decided
diagnostic: W-HINWEIS-33
decisions:
  - "[[ADR-0125]]"
---
# FAIL-40 Hinweis: `:hold` vor einem Port für Events

> Geht ein `try` mit `:hold` in ein `send` an einen Port für Events, gibt `check` einen Hinweis.

Satz S10d zu P10 ([[ADR-0125]]), aus `ne-abschluss.md` 5.2a: Der gehaltene Wert geht in jedem Tick noch einmal hinaus, als neues Event. Hier kommen nach dem ersten nur noch Wiederholungen, und der Zähler läuft weiter:

```fuga finding=W-HINWEIS-33@4 value=0,1,2,3
(defisland a :tick 60 :out [(e (Events Int))]
  (let [i (+ (prev i 0) 1)]
    (send
      (try (at! [1 2] i) :hold 0) -> e)))
(let [c (fold (prev c 0) (port a e) (fn [n _] (+ n 1)))] c)
```

An einem Port, der einen Wert trägt, ist Halten genau das, was er ohnehin tut ([[FAIL-08]]), und kein Hinweis:

```fuga clean value=0,2,2,2
(defisland a :tick 60 :out [(e Int :init 0)]
  (let [i (+ (prev i 0) 1)]
    (send
      (try (at! [1 2] i) :hold 0) -> e)))
(port a e)
```

Auch durch einen Operator, auch unter einem zweiten Namen, durch eine Methode, einen Parameter und den Namen eines `for-each` geht er dorthin:

```fuga finding=W-HINWEIS-33@2
(defop lies [(i Int)] -> Int
  (try (at! [1 2] i) :hold 0))
(defisland a :tick 60 :out [(e (Events Int))]
  (let [i (+ (prev i 0) 1)]
    (send (lies i) -> e)))
(port a e)
```

```fuga finding=W-HINWEIS-33@5
(defop doppelt [(x Int)] -> Int (* 2 x))
(defisland a :tick 60 :out [(e (Events Int))]
  (let [i (+ (prev i 0) 1)
        z doppelt]
    (send (z (try (at! [1 2] i) :hold 0)) -> e)))
(port a e)
```

```fuga finding=W-HINWEIS-33@5
(definterface Doppelt [t] (doppelt [(x t)] -> t))
(instance Doppelt Int (doppelt [x] (* 2 x)))
(defisland a :tick 60 :out [(e (Events Int))]
  (let [i (+ (prev i 0) 1)]
    (send (doppelt (try (at! [1 2] i) :hold 0)) -> e)))
(port a e)
```

```fuga finding=W-HINWEIS-33@4
(defisland a :tick 60 :out [(e (Events Int))]
  (let [i (+ (prev i 0) 1)]
    (for-each [x
               (try (at! [[1] [2]] i) :hold (list Int))]
      (send x -> e))))
(port a e)
```

Sagt er nur, ob gesendet wird, geht nichts Altes hinaus:

```fuga clean
(defisland a :tick 60 :out [(e (Events Int))]
  (let [i (+ (prev i 0) 1)]
    (when (try (at! [true] i) :hold false)
      (send i -> e))))
(port a e)
```

## Modell

```python
@rule('FAIL-40')
def held_events(facts):
    for node, c, held in tries(facts):
        ports = [k.name for k in kept_after(node.path, facts, resting=False, outward=True, into=True) if k.kind == 'events'] if held else []
        if ports:
            yield Finding('W-HINWEIS-33', node.line, f'mit :hold geht der alte Wert in jedem Tick, in dem er fehlt, noch einmal an {", ".join(dict.fromkeys(ports))}, als neues Event')
```
