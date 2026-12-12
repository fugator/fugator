---
type: rule
id: DEFOP-17
title: "Ein Operator, der (entered?) nur liest, hat keinen Zustand"
status: proposed
decisions:
  - "[[ADR-0042]]"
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

Weil `frisch` keinen Zustand hat, darf ein `fn` ihn aufrufen ([[FN-11]]). Der `fn` steht auf oberster Ebene, und dort liest `frisch`:

```fuga clean value=true,false,false,false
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

## Modell

Der Wert braucht keinen eigenen Code: Der Körper liest an der Aufrufstelle, weil jeder Aufruf eine eigene Instanz ist ([[DEFOP-03]], [[ENTER-01]]). Dass der Operator keinen Zustand hat, folgt aus [[DEFOP-19]], denn `(entered?)` außerhalb eines eigenen Zweigs legt keine Zelle an. Was er an der Aufrufstelle liest, leitet der Prüfer ab, auch durch die Aufrufe in seinem Körper, die in keinem eigenen Zweig stehen ([[PURE-51]]); der Weg dorthin nennt die Operatoren und das `(entered?)`. Steht der Aufruf in einem eigenen Zweig, gilt [[DEFOP-18]].

```python
def reads_at_call(defop, facts, seen=()):
    """The way from the defop to an (entered?) it reads at its call, as a text; None if there is none."""
    if id(defop) in seen:
        return None
    name = defop.items[1].text
    for e in facts.notes.get('entered', []):
        if lies_in(e.path, defop.path) and not branch_between(defop, e, facts):
            return f'{name}: (entered?) in Zeile {e.line}'
    for call, callee in operator_calls(facts):
        if lies_in(call.path, defop.path) and not branch_between(defop, call, facts):
            rest = reads_at_call(callee, facts, seen + (id(defop),))
            if rest is not None:
                return f'{name}, {rest}'
    return None
```
