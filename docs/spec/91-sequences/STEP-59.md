---
type: rule
id: STEP-59
title: "Ein Ablauf mit Werten, den ein Swap an ein Ende brächte"
status: proposed
decisions:
  - "[[ADR-0168]]"
---
# STEP-59 Ein Ablauf mit Werten, den ein Swap an ein Ende brächte

> Kann ein Ablauf, der andere Werte als `()` gibt, nach einem Swap vom Partner seines Schritts aus an ein Ende kommen, ist die Stelle ein Verlust.

Antwort 1 auf [[NR-223]] ([[ADR-0168]]). Sein Schritt ist der, in dem er steht, oder bei einem fertigen Ablauf der letzte ([[STEP-50]]). Von vorn kommt ein Ablauf mit Werten nie an ein Ende ([[STEP-20]]). Nach einem Swap könnte er es, wenn der Partner hinter einem `(stay k)` steht, und dort gäbe kein Schritt mehr einen Wert. Der Bericht sagt den Verlust in dem Augenblick, in dem man den Fehler macht, und nach der Bestätigung beginnt der Ablauf von vorn ([[STEP-43]]).

Ein Licht steht zwei Bilder auf 1 und dann auf 2. Der Swap stellt die beiden Schritte um, und der laufende stünde als letzter da. Nach der Bestätigung beginnt der Ablauf mit seinem ersten Schritt:

```fuga finding=W-HINWEIS-27@3 value=2,3,3,3
(+ 1 (sequence (stay 1 :for 0.0333) (stay 2)))
;; === swap 1 confirm
(+ 1 (sequence (stay 2) (stay 1 :for 0.0333)))
```

Ohne die Bestätigung läuft die alte Fassung weiter ([[SWAP-13]]):

```fuga finding=W-HINWEIS-27@3 value=2,2,3,3
(+ 1 (sequence (stay 1 :for 0.0333) (stay 2)))
;; === swap 1
(+ 1 (sequence (stay 2) (stay 1 :for 0.0333)))
```

Ebenso, wenn ein fertiger Ablauf ohne Werte einen mit Werten bekommt; an seinem Ende stand er schon ([[STEP-50]]):

```fuga finding=W-HINWEIS-27@3 value=(),(),2,2 effects=1->p,-,-,-
(sequence (send 1 -> p))
;; === swap 2 confirm
(sequence (stay 2) (send 1 -> p))
```

Kommt hinter dem Partner noch ein `(stay k)`, gibt es kein Ende, und der Ablauf läuft von dort weiter:

```fuga finding=W-HINWEIS-27@3 value=2,2,4,4
(+ 1 (sequence (stay 1 :for 0.0333) (stay 2)))
;; === swap 1
(+ 1 (sequence (stay 2) (stay 1 :for 0.0333) (stay 3)))
```

Ein Ablauf, der nur `()` gibt, darf an ein Ende kommen ([[STEP-19]]); seine Stelle bleibt:

```fuga finding=W-HINWEIS-27@3 effects=-,-,1->p,-
(sequence (wait 0.0333) (repeat (wait 1.0)))
;; === swap 1
(sequence (repeat (wait 1.0)) (wait 0.0333) (send 1 -> p))
```

Es zählt jeder Weg, der von dort noch vor ihm liegt. Hier endet nur einer der beiden Zweige:

```fuga finding=W-HINWEIS-27@3 value=1,2,2
(sequence (stay 1 :for 0.0333) (stay 2))
;; === swap 1 confirm
(sequence (stay 2) (stay 1 :for 0.0333) (if true (stay 3) (stay 4 :for 1.0)))
```

```fuga finding=W-HINWEIS-27@3 value=1,1,3
(sequence (stay 1 :for 0.0333) (stay 2))
;; === swap 1
(sequence (stay 2) (stay 1 :for 0.0333) (if true (stay 3) (stay 4)))
```

Steht der Partner in einem `repeat` ohne `:times`, beginnt der von neuem; mit `:times` ist er irgendwann vorbei:

```fuga finding=W-HINWEIS-27@3 value=1,1,3,3,1,1
(sequence (stay 1 :for 0.0333) (stay 2))
;; === swap 1
(sequence (stay 2) (repeat (stay 1 :for 0.0333) (stay 3 :for 0.0333)))
```

```fuga finding=W-HINWEIS-27@3 value=1,2,2
(sequence (stay 1 :for 0.0333) (stay 2))
;; === swap 1 confirm
(sequence (stay 2) (repeat :times 2 (stay 1 :for 0.0333) (stay 3 :for 0.0333)))
```

Fragt der Ablauf gerade mit einem `(stay k :until c)`, liegt noch alles vor ihm, was dahinter steht:

```fuga finding=W-HINWEIS-27@5 value=1,7,2,2
(let [n (+ (prev n 0) 1)]
  (sequence (stay 1 :for 0.0) (let [x (stay 7 :until (if (< n 4) (None) (Some 8)))] (stay x))))
;; === swap 2 confirm
(let [n (+ (prev n 0) 1)]
  (sequence (stay 2) (let [x (stay 7 :until (if (< n 4) (None) (Some 8)))] (stay x :for 0.0333))))
```

```fuga finding=W-HINWEIS-27@5 value=1,7,7,8,8
(let [n (+ (prev n 0) 1)]
  (sequence (stay 1 :for 0.0) (let [x (stay 7 :until (if (< n 4) (None) (Some 8)))] (stay x))))
;; === swap 2
(let [n (+ (prev n 0) 1)]
  (sequence (stay 2) (let [x (stay 7 :until (if (< n 4) (None) (Some 8)))] (stay x))))
```

Auch jede weitere Bindung dieses `let` liegt noch vor ihm:

```fuga finding=W-HINWEIS-27@5 value=1,7,7,9,9
(let [n (+ (prev n 0) 1)]
  (sequence (stay 1 :for 0.0) (let [x (stay 7 :until (if (< n 4) (None) (Some 8)))] (stay x))))
;; === swap 2
(let [n (+ (prev n 0) 1)]
  (sequence (stay 2) (let [x (stay 7 :until (if (< n 4) (None) (Some 8)))
                           y (stay 9)]
                       (stay x :for 0.0333))))
```

An einem Loch hinter dem Partner bleibt der Ablauf stehen ([[STEP-58]]) und kommt an kein Ende:

```fuga finding=W-HINWEIS-27@3 value=1,1,_,_ unfinished=3
(sequence (stay 1 :for 0.0333) (stay 2))
;; === swap 1
(sequence (stay 2) (stay 1 :for 0.0333) (repeat :times _ (stay 3 :for 0.0333)))
```

```fuga finding=W-HINWEIS-27@5 value=1,7,7,_ unfinished=6
(let [n (+ (prev n 0) 1)]
  (sequence (stay 1 :for 0.0) (let [x (stay 7 :until (if (< n 4) (None) (Some 8)))] (stay x))))
;; === swap 2
(let [n (+ (prev n 0) 1)]
  (sequence (stay 2) (let [x (stay 7 :until (if (< n 4) (None) (Some 8)))]
                       (repeat :times _ (stay x :for 0.0333)))))
```

Fehlt dem Ablauf ein Wert, nach dem eine Form fragt, steht er davor ([[STEP-30]]). Auch von dort zählt jeder Weg, der noch vor ihm liegt. Hier käme hinter `x` nur ein Schritt, der endet, und der Ablauf beginnt von vorn:

```fuga finding=W-HINWEIS-30@2,W-HINWEIS-27@5,W-HINWEIS-30@5 value=_,_,2,2
(let [n (+ (prev n 0) 1)]
  (sequence (let [x (first! (if (< n 3) [] [5]))] (stay x))))
;; === swap 2 confirm
(let [n (+ (prev n 0) 1)]
  (sequence (stay 2) (let [x (first! (if (< n 3) [] [5]))] (stay x :for 0.0333))))
```

Kommt hinter `x` noch eine Bindung, die nicht endet, geht er von dort weiter:

```fuga finding=W-HINWEIS-30@2,W-HINWEIS-27@5,W-HINWEIS-30@5 value=_,_,9,9
(let [n (+ (prev n 0) 1)]
  (sequence (let [x (first! (if (< n 3) [] [5]))] (stay x))))
;; === swap 2 confirm
(let [n (+ (prev n 0) 1)]
  (sequence (stay 2) (let [x (first! (if (< n 3) [] [5])) y (stay 9)] (stay x :for 0.0333))))
```

Steht sie vor `x`, liegt sie schon hinter ihm, und er beginnt wieder von vorn:

```fuga finding=W-HINWEIS-30@2,W-HINWEIS-30@5 value=9,_,9,9
(let [n (+ (prev n 0) 1)]
  (sequence (let [y (stay 9 :for 0.0) x (first! (if (< n 3) [] [5]))] (stay x))))
;; === swap 2 confirm
(let [n (+ (prev n 0) 1)]
  (sequence (let [y (stay 9) x (first! (if (< n 3) [] [5]))] (stay x :for 0.0333))))
```

An einer Bedingung ebenso; ein Zweig, der endet, genügt:

```fuga finding=W-HINWEIS-30@2,W-HINWEIS-27@5,W-HINWEIS-30@5 value=_,_,3,3
(let [n (+ (prev n 0) 1)]
  (sequence (if (first! (if (< n 3) [] [true])) (stay 1) (stay 2))))
;; === swap 2 confirm
(let [n (+ (prev n 0) 1)]
  (sequence (stay 3) (if (first! (if (< n 3) [] [true])) (stay 1) (stay 2 :for 0.0333))))
```

Endet nach dem Swap schon der Schritt nicht mehr, in dem er steht, kommt er auch an kein Ende:

```fuga clean value=1,7,7,7
(let [n (+ (prev n 0) 1)]
  (sequence (stay 1 :for 0.0) (let [x (stay 7 :until (if (< n 4) (None) (Some 8)))] (stay 6))))
;; === swap 2 confirm
(let [n (+ (prev n 0) 1)]
  (sequence (stay 1 :for 0.0) (let [x (stay 7)] (stay 6 :for 0.0333))))
```

Scheitert der Ausdruck in jedem Tick, wartet der Ablauf auch nach dem Swap davor:

```fuga finding=W-HINWEIS-30@1,W-HINWEIS-30@3 value=1,1,_,_
(sequence (stay 1 :for 0.0333) (let [x (raise "x")] (stay x)))
;; === swap 3 confirm
(sequence (stay 1 :for 0.0333) (let [x (raise "x")] (stay x)))
```

## Modell

Ein `together` steht in einem Ablauf mit Werten nie ([[STEP-17]], [[STEP-26]]). `kept_by_sequences` ([[STEP-43]]) fragt es für den Partner jedes Schritts, in dem der Ablauf steht.

```python
def may_end(way, running, facts):
    """Can a sequence come to the end of these steps, one after the other, from those among them that it stands in?"""
    at = next(i for i, s in enumerate(way) if any(lies_in(r, s.path) for r in running))
    step, later = way[at], way[at + 1:]
    stays = lambda steps: any(never_ends(s, facts, True) for s in steps)
    if stays(later + (step,) * (step.path in running)):
        return False
    if step.path in running:
        return True
    asked, on = ways(step, facts)
    here = [k for k, a in enumerate(asked) if a.path in running]    # also before what lacks its value (STEP-30)
    if here:
        return not stays(asked[here[0]:]) and not all(stays(way) for way in on)
    return (role(step, facts) != 'repeat' or bool(asked)) and any(may_end(way, running, facts) for way in on if any(lies_in(r, s.path) for r in running for s in way))
```
