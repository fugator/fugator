---
type: rule
id: DEFOP-17
title: "Ein Operator, der (entered?) nur liest, hat keinen Zustand"
status: proposed
decisions:
  - "[[ADR-0042]]"
implementation: "kein eigener Code für den Wert: Der Körper liest an der Aufrufstelle, weil jeder Aufruf eine eigene Instanz ist ([[DEFOP-03]], [[ENTER-01]]). Dass der Operator keinen Zustand hat, leitet das Modell nicht ab (Kasten `derived` in [[52-defop]])"
---
# DEFOP-17 Ein Operator, der `(entered?)` nur liest, hat keinen Zustand

> Ein Operator, der `(entered?)` außerhalb seiner eigenen Zweige und Element-Körper liest, hat keinen Zustand und liest an seiner Aufrufstelle: `(frisch)` ergibt true, false, false, false; in einem Zweig aufgerufen, wie in `(if (< 1 t) (frisch) false)`, false, true, false, false.

Z4 ([[ADR-0042]]), mit `(defop frisch [] -> Bool (entered?))`. Lesen macht einen Operator nicht unrein (kern 3 Nr. 1, Nachtrag vom 03.12.2026), und für einen Operator ist der Kontext von `(entered?)` die Aufrufstelle (kern 4.4 Nr. 1). Ein Bit, das Zustand wäre, entsteht nur in einem eigenen Zweig ([[PURE-01]]); ruft ein Startwert oder ein `defop` `frisch` dort auf, sagt [[DEFOP-18]], wessen Zustand es wird.

Das Modell rechnet beide Werte schon:

```fuga clean value=true,false,false,false
(defop frisch [] -> Bool (entered?))
(frisch)
```

```fuga clean value=false,true,false,false
(defop frisch [] -> Bool (entered?))
(let [t (+ (prev t 0) 1)]
  (if (< 1 t) (frisch) false))
```

Weil `frisch` keinen Zustand hat, darf ein `fn` ihn aufrufen ([[FN-11]]); das Modell hält dort an, weil es nicht ableitet, ob ein Operator Zustand hat:

```fuga clean open=derived
(defop frisch [] -> Bool (entered?))
(let [f (fn [] (frisch))]
  (f))
```

In seinem eigenen Element-Körper gilt der Satz nicht: Liest `e` dort `(entered?)`, ist das Bit Zustand von `e` ([[PURE-01]]), und ein `fn`, der `e` aufruft, ist E-REIN-01 am Aufruf in Zeile 2 ([[FN-13]]). Das Modell kennt `for-each` nicht (Kasten `library` in [[20-expressions]]):

```fuga open=library
(defop e [(xs (List Int))] -> (List Bool) (for-each [x xs] (entered?)))
(let [f (fn [] (e (list 1 2)))]
  (f))
```
