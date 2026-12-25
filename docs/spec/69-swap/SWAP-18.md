---
type: rule
id: SWAP-18
title: "Eine Zelle ohne eigenen Namen"
status: decided
decisions:
  - "[[ADR-0098]]"
implementation: "`partner` ([[69-swap]]) gibt der Zelle einer Form, die der ganze Wert einer Bindung ist, die Form an dieser Bindung in B, und nur, wenn es dieselbe ist (`form_kind` in [[SWAP-19]]); jede andere Zelle ohne Namen ordnet [[SWAP-19]]"
---
# SWAP-18 Eine Zelle ohne eigenen Namen

> Eine Zelle ohne eigenen Namen, die der ganze Wert einer Bindung ist, folgt beim Swap dieser Bindung, wenn dort in der neuen Fassung dieselbe Form steht.

Der Satz aus [[ADR-0098]]; bis dahin stand hier als Auslegung „Eine Zelle ohne eigenen Namen, die der ganze Wert einer Bindung ist, trägt deren Namen.“ N8 ([[ADR-0074]]) schließt die Stelle mit dem Namen: „Island, Bindung, Operator (mit Nummer, wo nötig), Element-Schlüssel, Zweig, Schritt, Name.“ Die Zelle eines `prev` oder eines `every-when` hat keinen eigenen Namen ([[PREV-02]], [[EVERY-03]]). Ist die Form der ganze Wert einer Bindung, nennt deren Name sie eindeutig, wie in jedem Beispiel aus F5. Hier hält `v` den vorigen Wert von `(* 2 t)`, und in Fassung B nimmt die Zelle von `(prev (* 3 t) 0)` ihn auf; zu jedem `prev` über einem Ausdruck ohne Namen gibt der Prüfer seine Warnung ([[PREV-05]]):

```fuga finding=W-ZUSTAND-03@2,W-ZUSTAND-03@6 value=1,4,7,10,17,21
(let [t (+ (prev t 0) 1)
      v (prev (* 2 t) 0)]
  (+ t v))
;; === swap 3
(let [t (+ (prev t 0) 1)
      v (prev (* 3 t) 0)]
  (+ t v))
```

Dieselbe Form heißt hier: wieder ein `prev` über einem Ausdruck. Es folgt der Bindung auch, wenn sich der Code seines Ausdrucks ändert, nicht nur ein Wert darin ([[SWAP-02]]), wie eine Zelle mit Namen ihrem Namen folgt ([[SWAP-08]]). Aus `(* 2 t)` wird `(+ t t t)`, und die Zelle nimmt den vorigen Wert auf:

```fuga finding=W-ZUSTAND-03@2,W-ZUSTAND-03@6 value=1,4,7,10,17,21
(let [t (+ (prev t 0) 1)
      v (prev (* 2 t) 0)]
  (+ t v))
;; === swap 3
(let [t (+ (prev t 0) 1)
      v (prev (+ t t t) 0)]
  (+ t v))
```

Steht die Form nur in einem Teil des Werts oder in keiner Bindung, nennt kein Name ihre Zelle; dann ordnet der Swap sie wie Formen derselben Art ([[SWAP-19]]). Hier steht an derselben Stelle nur ein `prev`, und die Zelle nimmt den vorigen Wert auf:

```fuga finding=W-ZUSTAND-03@2,W-ZUSTAND-03@5 value=1,4,7,10,17,21
(let [t (+ (prev t 0) 1)]
  (+ t (prev (* 2 t) 0)))
;; === swap 3
(let [t (+ (prev t 0) 1)]
  (+ t (prev (* 3 t) 0)))
```

Binden zwei `let` denselben Namen, ordnet [[SWAP-19]] sie, und die Zelle folgt ihrem `let`, auch wenn kein `prev` den Namen liest:

```fuga finding=W-ZUSTAND-03@2,W-ZUSTAND-03@2,W-ZUSTAND-03@5,W-ZUSTAND-03@5 value=0,102,204,306,4012,5015
(let [t (+ (prev t 0) 1)]
  (+ (let [v (prev (* 2 t) 0)] v) (let [v (prev (* 100 t) 0)] v)))
;; === swap 3
(let [t (+ (prev t 0) 1)]
  (+ (let [v (prev (* 3 t) 0)] v) (let [v (prev (* 1000 t) 0)] v)))
```

Steht in Fassung B an der Bindung keine solche Form mehr, findet der Swap die Zelle nicht, und ohne `confirm` wird er abgelehnt; Fassung A rechnet weiter:

```fuga finding=W-ZUSTAND-03@2 value=1,4,7,10,13,16
(let [t (+ (prev t 0) 1)
      v (prev (* 2 t) 0)]
  (+ t v))
;; === swap 3
(let [t (+ (prev t 0) 1)
      v (* 2 t)]
  (+ t v))
```

Ebenso, wenn dort eine andere Form steht, etwa ein `every-when` statt eines `prev`:

```fuga finding=W-ZUSTAND-03@2 value=1,4,7,10,13,16
(let [t (+ (prev t 0) 1)
      v (prev (* 2 t) 0)]
  (+ t v))
;; === swap 3
(let [t (+ (prev t 0) 1)
      v (every-when true (* 2 t))]
  (+ t v))
```

Ebenso, wenn dort nur noch eine Zahl steht; mit `confirm` gilt sie:

```fuga finding=W-ZUSTAND-03@2 value=1,4,7,9,10,11
(let [t (+ (prev t 0) 1)
      v (prev (* 2 t) 0)]
  (+ t v))
;; === swap 3 confirm
(let [t (+ (prev t 0) 1)
      v 5]
  (+ t v))
```

Und wo dort ein `prev` auf einen Namen steht, denn es liest die Zelle dieses Namens und hält keine eigene ([[PREV-02]]):

```fuga finding=W-ZUSTAND-03@2 value=1,4,7,10,13,16
(let [t (+ (prev t 0) 1)
      v (prev (* 2 t) 0)]
  (+ t v))
;; === swap 3
(let [t (+ (prev t 0) 1)
      v (prev t 0)]
  (+ t v))
```

Ein `every-when`, dessen Körper `(entered?)` liest, hält fest, was in seinem Kontext eingetreten ist ([[ENTER-08]]); findet der Swap das `every-when` nicht, verliert er auch das:

```fuga clean value=true,true,false,false,false,false
(let [t (+ (prev t 0) 1)
      h (every-when (= (mod t 2) 1) (entered?))]
  h)
;; === swap 3
(let [t (+ (prev t 0) 1)
      g (every-when (= (mod t 2) 1) (entered?))]
  g)
```

Eine andere Lesart war, eine solche Zelle immer als Verlust zu zählen. Dann verlöre jeder Swap, der den Körper eines `every-when` ändert, dessen Zelle, schon ein Swap auf dieselbe Fassung verlöre sie gegen [[SWAP-02]], und F5 hätte ohne `confirm` keine Antwort, die sich zeigen ließe. Die Warnung von [[PREV-05]] bleibt richtig: Der Zustand geht verloren, sobald die Form nicht mehr der ganze Wert ihrer Bindung ist oder die Bindung anders heißt.
