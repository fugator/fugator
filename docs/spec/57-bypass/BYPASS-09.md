---
type: rule
id: BYPASS-09
title: "`(entered?)` in einem `bypass`"
status: decided
decisions:
  - "[[ADR-0132]]"
---
# BYPASS-09 `(entered?)` in einem `bypass`

> Ist der Zweig eines `bypass` der Kontext eines `(entered?)`, ist es wahr, wenn der Aufruf bei der vorigen Aktivierung des Kontexts darum überbrückt war, und sonst, was es ohne das `bypass` wäre.

Satz S9 ([[ADR-0132]], Karte 3), eine Ausnahme von [[ENTER-01]], [[ENTER-02]] und [[ENTER-06]]. Mit `false` ändert ein `bypass` deshalb nichts, auch wenn es stehen bleibt. Hier pausiert eine Szene in Tick 3. Wenn sie wiederkommt, beginnt `frisch` neu, wie ohne das `bypass`; mit dem `if`, für das es steht, klänge der alte Hall in Tick 4 mit 2.0 weiter:

```fuga clean value=8.0,4.0,0.0,0.0,0.0
(defop frisch [(x Float)] -> Float
  (reset-when (entered?)
    (let [s (max x (* 0.5 (prev s 0.0)))] s)))
(let [t (+ (prev t 0) 1)
      ton (if (= t 1) 8.0 0.0)]
  (if (= t 3) 0.0 (bypass false (frisch ton))))
```

```fuga clean value=8.0,4.0,0.0,2.0,1.0
(defop frisch [(x Float)] -> Float
  (reset-when (entered?)
    (let [s (max x (* 0.5 (prev s 0.0)))] s)))
(let [t (+ (prev t 0) 1)
      ton (if (= t 1) 8.0 0.0)]
  (if (= t 3) 0.0 (let [x ton] (if false x (frisch x)))))
```

Schaltet das Programm den Aufruf wieder ein, tritt der Zweig ein. In Tick 3 kommt der `ton` durch, und in Tick 4 beginnt `frisch` neu:

```fuga clean value=8.0,4.0,0.0,0.0,0.0
(defop frisch [(x Float)] -> Float
  (reset-when (entered?)
    (let [s (max x (* 0.5 (prev s 0.0)))] s)))
(let [t (+ (prev t 0) 1)
      ton (if (= t 1) 8.0 0.0)]
  (bypass (= t 3) (frisch ton)))
```

Der erste Eingang steht nicht im Zweig ([[BYPASS-01]]). Ein `(entered?)` in ihm merkt vom Umschalten nichts, eines im Rest des Aufrufs schon:

```fuga clean value=1,0,0,0,0
(let [t (+ (prev t 0) 1)]
  (bypass (= t 3) (+ (if (entered?) 1 0) 0)))
```

```fuga clean value=1,0,0,1,0
(let [t (+ (prev t 0) 1)]
  (bypass (= t 3) (+ 0 (if (entered?) 1 0))))
```

Liegt im Aufruf ein eigener Zweig um das `(entered?)`, ist der sein Kontext ([[ENTER-02]]). Um ihn liegt der Zweig des `bypass`, und als der zuletzt lief, in Tick 2, war er aktiv; er tritt also nicht neu ein ([[ENTER-01]]):

```fuga clean value=1,0,0,0,0
(let [t (+ (prev t 0) 1)]
  (bypass (= t 3) (+ 0 (if (< 0 t) (if (entered?) 1 0) 0))))
```

Stehen zwei `bypass` ineinander, genügt es, dass eines überbrückt war:

```fuga clean value=1,0,0,1,0
(let [t (+ (prev t 0) 1)]
  (bypass (= t 3) (bypass false (+ 0 (if (entered?) 1 0)))))
```

Nach [[ENTER-06]] löscht ein `reset-when` um einen Kontext dessen Vorgeschichte, und der Kontext tritt ein. Um den Zweig eines `bypass` ist es nur ein Eintritt, wo es ohne das `bypass` einer wäre. Hier läse `(entered?)` die oberste Ebene, und die trifft der Reset nicht ([[ENTER-07]]):

```fuga clean value=1,0,0,0,0
(let [t (+ (prev t 0) 1)]
  (reset-when (= t 3) (bypass false (+ 0 (if (entered?) 1 0)))))
```

Dass der Aufruf überbrückt war, vergisst ein Reset nicht. Schaltet das Programm ihn im Tick des Resets wieder ein, tritt er ein:

```fuga clean value=1,0,0,1,0
(let [t (+ (prev t 0) 1)]
  (reset-when (= t 4) (bypass (= t 3) (+ 0 (if (entered?) 1 0)))))
```

Im Körper eines `every-when` gilt ein Eintritt bis zum nächsten Lauf ([[ENTER-08]]), auch dieser. Der Aufruf ist in Tick 2 überbrückt und tritt in Tick 3 ein, aber der Körper läuft erst wieder in Tick 4 und sieht den Eintritt dort; danach sieht er ihn nicht noch einmal:

```fuga clean value=100,0,100,100,100,6
(let [t (+ (prev t 0) 1)]
  (bypass (= t 2) (+ 0 (every-when (= (mod t 2) 0) (if (entered?) 100 t)))))
```

## Modell

`contexts_of` in [[ENTER-02]] gibt vor dem Kontext auch die Zweige jedes `bypass`, das dazwischen steht, und `(entered?)` ist wahr, wenn einer von ihnen eintritt ([[ENTER-01]]). Fehlt dem Zweig eines `bypass` das Bit, war der Aufruf nicht überbrückt, sondern das `if` darum lief noch nie: im ersten Tick seines Kontexts und nach einem Swap, der das `bypass` gelegt hat ([[BYPASS-06]]). Dann sagt er nichts, und es gilt der Kontext darum. Ein Reset lässt ihm sein Bit (`KEPT` in [[RESET-02]]). Welche Zweige das sind, gibt der Prüfer dem Lauf mit den Typen mit.

```python
def of_bypass(place, run):
    """Is this the branch in which the call of a bypass stands?"""
    return (HULL, written(place)) in run.types


def bypass_branches(trees):
    """For the run: the branch in which the call of each bypass stands, by its place."""
    return {(HULL, node.path + (2, 3)): node for tree in trees for node in nodes_of(tree) if is_hull(node)}


def was_bypassed(cell, run):
    """Does this cell hold whether a call was bypassed? A reset leaves it."""
    return cell[1] == ENTRY and of_bypass(cell[0], run)


THROUGH.append(of_bypass)
KEPT.append(was_bypassed)
TYPED.append(bypass_branches)
```
