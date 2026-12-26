---
type: rule
id: FAIL-39
title: "Hinweis: Ein Ersatz in einer Zelle einer exakten Island"
status: decided
diagnostic: W-HINWEIS-32
decisions:
  - "[[ADR-0125]]"
---
# FAIL-39 Hinweis: Ein Ersatz in einer Zelle einer exakten Island

> Geht der Ersatz eines `try` in einer Island mit `:exact` in eine Zelle, gibt `check` einen Hinweis.

Satz S10c zu P10 ([[ADR-0125]]), aus `ne-abschluss.md` 5.2a: In einer exakten Island rechnen mehrere Rechner dasselbe, und ein Ersatz, der in eine Zelle geht, bleibt dort für immer. `s` summiert ihn:

```fuga finding=W-HINWEIS-32@4 value=0
(defisland licht :tick 4 :replicate :exact :out [(n Int :init 0)]
  (let [i (+ (prev i 0) 1)
        s (+ (prev s 0)
             (try (at! [1 2] i) :else 0))]
    (send s -> n)))
(port licht n)
```

Ohne `:exact` oder ohne Zelle gibt es keinen:

```fuga clean value=0
(defisland licht :tick 60 :out [(n Int :init 0)]
  (let [i (+ (prev i 0) 1)
        s (+ (prev s 0)
             (try (at! [1 2] i) :else 0))]
    (send s -> n)))
(port licht n)
```

```fuga clean value=0
(defisland licht :tick 4 :replicate :exact :out [(n Int :init 0)]
  (let [i (+ (prev i 0) 1)]
    (send (try (at! [1 2] i) :else 0) -> n)))
(port licht n)
```

In die Zelle geht er auch durch das Ergebnis eines Operators, auch unter einem zweiten Namen, durch einen Parameter und durch den Namen eines Musters oder eines `for-each`:

```fuga finding=W-HINWEIS-32@2 value=0
(defop lies [(i Int)] -> Int
  (try (at! [1 2] i) :else 0))
(defisland licht :tick 4 :replicate :exact :out [(n Int :init 0)]
  (let [i (+ (prev i 0) 1)
        s (+ (prev s 0) (lies i))]
    (send s -> n)))
(port licht n)
```

```fuga finding=W-HINWEIS-32@2 value=0
(defop lies [(i Int)] -> Int
  (try (at! [1 2] i) :else 0))
(defisland licht :tick 4 :replicate :exact :out [(n Int :init 0)]
  (let [i (+ (prev i 0) 1)
        z lies
        s (+ (prev s 0) (z i))]
    (send s -> n)))
(port licht n)
```

```fuga finding=W-HINWEIS-32@6 value=0
(defop summe [(x Int)] -> Int
  (let [s (+ (prev s 0) x)] s))
(defisland licht :tick 4 :replicate :exact :out [(n Int :init 0)]
  (let [i (+ (prev i 0) 1)]
    (send (summe
            (try (at! [1 2] i) :else 0)) -> n)))
(port licht n)
```

```fuga finding=W-HINWEIS-32@4 value=0
(defisland licht :tick 4 :replicate :exact :out [(n Int :init 0)]
  (let [i (+ (prev i 0) 1)]
    (send (match
            (try (at! [(Some 1)] i) :else (None))
            ((Some x) (let [s (+ (prev s 0) x)] s))
            ((None) 0)) -> n)))
(port licht n)
```

```fuga finding=W-HINWEIS-32@4 value=0
(defisland licht :tick 4 :replicate :exact :out [(n Int :init 0)]
  (let [i (+ (prev i 0) 1)]
    (send (sum (for-each [x
                          (try (at! [[1] [2]] i) :else [0]) :key x]
                 (let [s (+ (prev s 0) x)] s))) -> n)))
(port licht n)
```

Sagt der Ersatz nur, ob etwas läuft, geht er in keine Zelle:

```fuga clean value=0
(defisland licht :tick 4 :replicate :exact :out [(n Int :init 0)]
  (let [i (+ (prev i 0) 1)]
    (send (if (try (at! [true] i) :else false)
            (let [s (+ (prev s 0) 1)] s)
            0) -> n)))
(port licht n)
```

Ein Name, den ein `let` darunter an anderes bindet, bringt ihn nicht mit:

```fuga clean value=0
(defisland licht :tick 4 :replicate :exact :out [(n Int :init 0)]
  (let [i (+ (prev i 0) 1)]
    (send (sum (for-each [x (try (at! [[1] [2]] i) :else [0]) :key x]
                 (let [y i
                       s (+ (prev s 0) y)] s))) -> n)))
(port licht n)
```

## Modell

```python
@rule('FAIL-39')
def made_up_in_a_cell(facts):
    heads = [island_head(n) for n in facts.notes.get('islands', [])]
    places = belonging([e.path for head in heads if head is not None and is_exact(head) for e in head.body], facts)
    for node, c, held in tries(facts):
        cells = [k.name for k in kept_after(node.path, facts, resting=False, outward=True, into=True) if k.kind == 'cell']
        if cells and any(lies_in(node.path, p) for p in places):
            yield Finding('W-HINWEIS-32', node.line, f'der Ersatz dieses try geht in einer exakten Island in {", ".join(dict.fromkeys(cells))}')
```
