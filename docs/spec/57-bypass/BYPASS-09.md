---
type: rule
id: BYPASS-09
title: "`(entered?)` in einem `bypass`"
status: decided
decisions:
  - "[[ADR-0132]]"
---
# BYPASS-09 `(entered?)` in einem `bypass`

> Im Zweig eines `bypass` ist `(entered?)` wahr, wenn der Aufruf bei der vorigen Aktivierung des Kontexts darum überbrückt war, und sonst, was es ohne das `bypass` wäre.

Satz S9 ([[ADR-0132]], Karte 3), eine Ausnahme von [[ENTER-01]] und [[ENTER-02]]. Mit `false` ändert ein `bypass` deshalb nichts, auch wenn es stehen bleibt. Hier pausiert eine Szene in Tick 3. Wenn sie wiederkommt, beginnt `frisch` neu, wie ohne das `bypass`; mit dem `if`, für das es steht, klänge der alte Hall in Tick 4 mit 2.0 weiter:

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

Stehen zwei ineinander, genügt es, dass eines überbrückt war:

```fuga clean value=1,0,0,1,0
(let [t (+ (prev t 0) 1)]
  (bypass (= t 3) (bypass false (+ 0 (if (entered?) 1 0)))))
```

Ein `reset-when` um ein `bypass` ist für das `(entered?)` darin nur ein Eintritt, wo es ohne das `bypass` einer wäre ([[ENTER-07]]). Hier läse es die oberste Ebene, und die trifft der Reset nicht:

```fuga clean value=1,0,0,0,0
(let [t (+ (prev t 0) 1)]
  (reset-when (= t 3) (bypass false (+ 0 (if (entered?) 1 0)))))
```

Mit dem Zustand darin löscht ein Reset auch, dass der Aufruf überbrückt war. Nach ihm gibt es keine vorige Aktivierung, wie im ersten Tick:

```fuga clean value=1,0,0,0,0
(let [t (+ (prev t 0) 1)]
  (reset-when (= t 4) (bypass (= t 3) (+ 0 (if (entered?) 1 0)))))
```

Im Körper eines `every-when` gilt ein Eintritt bis zum nächsten Lauf ([[ENTER-08]]), auch dieser. Der Aufruf ist in Tick 2 überbrückt und tritt in Tick 3 ein, aber der Körper läuft erst wieder in Tick 4 und sieht den Eintritt dort; danach sieht er ihn nicht noch einmal:

```fuga clean value=100,0,100,100,100,6
(let [t (+ (prev t 0) 1)]
  (bypass (= t 2) (+ 0 (every-when (= (mod t 2) 0) (if (entered?) 100 t)))))
```

## Modell

`contexts_of` in [[ENTER-02]] gibt vor dem Kontext auch die Zweige jedes `bypass`, das dazwischen steht, und `(entered?)` ist wahr, wenn einer von ihnen eintritt ([[ENTER-01]]). Fehlt dem Zweig eines `bypass` das Bit, war er nicht überbrückt, sondern lief noch nie: im ersten Tick, nach einem Reset und nach einem Swap, der das `bypass` gelegt hat ([[BYPASS-06]]). Dann sagt er nichts, und es gilt der Kontext darum. Welche Zweige das sind, gibt der Prüfer dem Lauf mit den Typen mit.

```python
def of_bypass(place, run):
    """Is this the branch in which the call of a bypass stands?"""
    return (HULL, written(place)) in run.types


def bypass_branches(trees):
    """For the run: the branch in which the call of each bypass stands, by its place."""
    return {(HULL, node.path + (2, 3)): node for tree in trees for node in nodes_of(tree) if is_hull(node)}


THROUGH.append(of_bypass)
TYPED.append(bypass_branches)
```
