---
type: rule
id: BYPASS-06
title: "`(entered?)` über einen Swap"
status: decided
decisions:
  - "[[ADR-0132]]"
---
# BYPASS-06 `(entered?)` über einen Swap

> Legt ein Swap ein `bypass` um einen Ausdruck, übernimmt dessen Zweig das Bit für `(entered?)` vom Kontext darum; entfernt einer es, ist dieses Bit kein Verlust.

Satz S6 ([[ADR-0132]]), eine Ausnahme von [[ENTER-14]] („Neuer Kontext: Eintritt.“) und [[SWAP-12]]. Der Zweig, in dem der Aufruf jetzt steht, ist ein neuer Kontext; der Aufruf darin lief aber schon. Ein `bypass` mit `false`, das der Swap um ihn legt, ändert deshalb nichts. `frisch` beginnt bei jedem Eintritt neu, und hier tritt nichts ein:

```fuga clean value=8.0,4.0,2.0,1.0,0.5
(defop frisch [(x Float)] -> Float
  (reset-when (entered?)
    (let [s (max x (* 0.5 (prev s 0.0)))] s)))
(let [t (+ (prev t 0) 1)
      ton (if (= t 1) 8.0 0.0)]
  (frisch ton))
;; === swap 2
(defop frisch [(x Float)] -> Float
  (reset-when (entered?)
    (let [s (max x (* 0.5 (prev s 0.0)))] s)))
(let [t (+ (prev t 0) 1)
      ton (if (= t 1) 8.0 0.0)]
  (bypass false (frisch ton)))
```

Mit dem `if`, für das es steht, wäre es ein Eintritt, und der Zustand hätte eine andere Stelle:

```fuga clean value=8.0,4.0,0.0,0.0,0.0
(defop frisch [(x Float)] -> Float
  (reset-when (entered?)
    (let [s (max x (* 0.5 (prev s 0.0)))] s)))
(let [t (+ (prev t 0) 1)
      ton (if (= t 1) 8.0 0.0)]
  (frisch ton))
;; === swap 2 confirm
(defop frisch [(x Float)] -> Float
  (reset-when (entered?)
    (let [s (max x (* 0.5 (prev s 0.0)))] s)))
(let [t (+ (prev t 0) 1)
      ton (if (= t 1) 8.0 0.0)]
  (let [x ton] (if false x (frisch x))))
```

Schaltet man wieder ein, was überbrückt war, tritt der Zweig ein, weil er dazwischen nicht lief ([[ENTER-01]]):

```fuga clean value=8.0,4.0,0.0,0.0,0.0,0.0
(defop frisch [(x Float)] -> Float
  (reset-when (entered?)
    (let [s (max x (* 0.5 (prev s 0.0)))] s)))
(let [t (+ (prev t 0) 1)
      ton (if (= t 1) 8.0 0.0)]
  (frisch ton))
;; === swap 2
(defop frisch [(x Float)] -> Float
  (reset-when (entered?)
    (let [s (max x (* 0.5 (prev s 0.0)))] s)))
(let [t (+ (prev t 0) 1)
      ton (if (= t 1) 8.0 0.0)]
  (bypass true (frisch ton)))
;; === swap 4
(defop frisch [(x Float)] -> Float
  (reset-when (entered?)
    (let [s (max x (* 0.5 (prev s 0.0)))] s)))
(let [t (+ (prev t 0) 1)
      ton (if (= t 1) 8.0 0.0)]
  (bypass false (frisch ton)))
```

Entfernt ein Swap das `bypass`, liest `(entered?)` wieder den Kontext darum. Das Bit des Zweigs verschwindet, und der Swap braucht dafür keine Bestätigung ([[SWAP-14]]):

```fuga clean value=true,false,false,false
(bypass false (= true (entered?)))
;; === swap 2
(= true (entered?))
```

Dasselbe gilt für ein `(entered?)` im Körper eines `every-when`, der den Eintritt bis zu seinem nächsten Lauf behält ([[ENTER-08]]). Der Körper läuft hier in Tick 1, mit dem Eintritt, und dann in Tick 4. Dort sieht er keinen, ob der Swap nach Tick 2 das `bypass` um ihn legt oder es entfernt:

```fuga clean value=100,100,100,4,4
(let [t (+ (prev t 0) 1)]
  (if (< 0 t) (+ 0 (every-when (= t 4) (if (entered?) 100 t))) 0))
;; === swap 2
(let [t (+ (prev t 0) 1)]
  (if (< 0 t) (bypass false (+ 0 (every-when (= t 4) (if (entered?) 100 t)))) 0))
```

```fuga clean value=100,100,100,4,4
(let [t (+ (prev t 0) 1)]
  (if (< 0 t) (bypass false (+ 0 (every-when (= t 4) (if (entered?) 100 t)))) 0))
;; === swap 2
(let [t (+ (prev t 0) 1)]
  (if (< 0 t) (+ 0 (every-when (= t 4) (if (entered?) 100 t))) 0))
```

## Modell

Der Zweig, in dem der Aufruf eines `bypass` steht, hat kein Bit, solange das `if` darum noch nie lief: im ersten Tick seines Kontexts oder nach einem Swap, der das `bypass` darum gelegt hat. In diesem Tick liest `(entered?)` durch ihn hindurch, was es ohne das `bypass` läse. Im ersten Tick des Kontexts ist das wahr, wie [[BYPASS-01]] es verlangt; nach dem Swap ist es, was der Kontext darum sagt. Hat ein `reset-when` das Bit in diesem Tick gelöscht, tritt der Zweig ein wie jeder andere ([[ENTER-06]]). Welche Zweige das sind, gibt der Prüfer dem Lauf mit den Typen mit.

Was sich der Körper eines `every-when` von den Eintritten merkt ([[ENTER-08]]), übernimmt der Zweig in demselben Tick. Umgekehrt merkt sich ein Körper, der in einem `bypass` läuft, die Eintritte auch am Kontext darum; dort liest er sie, wenn ein Swap das `bypass` entfernt.

```python
def of_bypass(place, run):
    """Is this the branch in which the call of a bypass stands?"""
    return (HULL, written(place)) in run.types


def not_yet_run(place, run):
    """Has the if of this bypass never run in its context, nor begun anew in this tick?"""
    return of_bypass(place, run) and (place, ENTRY) not in run.cells and not any(lies_in(place, part) for part in run.anew)


def take_over(node, branch, run):
    """What the bodies in the branch know of the entries of the context around it, the branch knows from now on."""
    own, around = node.items[-1].path, context_of(node, run)
    if not_yet_run(own, run):
        run.fresh[(own, ENTRIES)] = entries(around, run)
        run.fresh.update({(own, name): seen for (place, name), seen in run.cells.items()
                          if place == around and isinstance(name, tuple) and lies_in(name[1], own)})


def note_run_around(node, run):
    """The body of an every-when that runs in a bypass notes the entries in the branch and in the context around it."""
    around = branches_around(node, run)
    for inner, outer in zip(around, around[1:]):
        if not of_bypass(inner, run):
            return
        for context in (inner, outer):
            run.fresh[(context, (ENTRY, node.path))] = entries(context, run)


def bypass_branches(trees):
    """For the run: the branch in which the call of each bypass stands, by its place."""
    return {(HULL, node.path + (2, 3)): node for tree in trees for node in nodes_of(tree) if is_hull(node)}


OPEN.append(not_yet_run)
BRANCHING.append(take_over)
RUNNING.append(note_run_around)
TYPED.append(bypass_branches)
```
