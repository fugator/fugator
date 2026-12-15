---
type: rule
id: PORT-14
title: "Kein Name verdeckt ein Ziel"
status: decided
decisions:
  - "[[ADR-0056]]"
implementation: "kein eigener Code: Das Ziel hinter `->` liest der Prüfer nicht als Namen, und `eval_send` sendet an den Ausgang dieses Namens (beide in [[61-ports]])"
---
# PORT-14 Kein Name verdeckt ein Ziel

> Ein Name aus einem `let`, ein Parameter oder ein Eingang verdeckt kein Ziel.

Aus F7, Antwort A ([[ADR-0056]]), als Satz N17. Das ist eine Ausnahme von [[LET-08]], dem Satz von [[ADR-0031]] („Eine Bindung verdeckt im ganzen `let`, was derselbe Name ohne Bindung meint.“): Hinter `->` verdeckt eine Bindung kein Ziel. So geht `(send strokes -> strokes)` in `01-julia` an den Ausgang `strokes`, mit dem Wert, den das `let` an `strokes` bindet. Ebenso verdeckt der Parameter eines `fn` kein Ziel; wie eine Wirkung in einem `fn` läuft, sagt [[62-effects]].

Ein Name aus einem `let`; `w` sendet 1, 2, 3, …:

```fuga clean value=0,2,4
(defisland w :tick 120 :out [(strokes Int :init 0)]
  (let [strokes (+ (prev strokes 0) 1)] (send strokes -> strokes)))
(port w strokes)
```

Ein Eingang; `b` gibt weiter, was es von `a` liest, unter demselben Namen:

```fuga clean value=0,-1,1
(defisland a :tick 120 :out [(n Int :init -1)]
  (let [k (+ (prev k -1) 1)] (send k -> n)))
(defisland b :tick 60 :in [(n Int :from a)] :out [(n Int :init 0)] (send n -> n))
(port b n)
```
