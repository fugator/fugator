---
type: rule
id: DEFOP-17
title: "Ein Operator, der (entered?) nur liest, hat keinen Zustand"
status: decided
decisions:
  - "[[ADR-0042]]"
---
# DEFOP-17 Ein Operator, der `(entered?)` nur liest, hat keinen Zustand

> Ein Operator, der `(entered?)` außerhalb seiner eigenen Zweige und Element-Körper liest, hat keinen Zustand und liest an seiner Aufrufstelle: `(frisch)` ergibt true, false, false, false; in einem Zweig aufgerufen, wie in `(if (< 1 t) (frisch) false)`, false, true, false, false.

Z4 ([[ADR-0042]]), mit `(defop frisch [] -> Bool (entered?))`. Lesen macht einen Operator nicht unrein (kern 3 Nr. 1, Nachtrag vom 03.12.2026), und für einen Operator ist der Kontext von `(entered?)` die Aufrufstelle (kern 4.4 Nr. 1). Eine Zelle legt `(entered?)` in einem eigenen Zweig an ([[PURE-01]]), und ein Körper eines `for-each`, der das Bit des Elements liest, hat Zustand ([[EACH-39]]). Ruft ein Startwert, ein `defop` oder ein `fn` `frisch` in einem eigenen Zweig oder Element-Körper auf, wird das Bit dort Zustand; wessen, sagen [[DEFOP-18]] und [[FN-12]].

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

In seinem eigenen Element-Körper gilt der Satz nicht: Liest `e` dort `(entered?)`, liest es das Bit des Elements ([[EACH-14]]) und nicht an seiner Aufrufstelle. Ein `fn`, der `e` in einem eigenen Zweig aufruft, bekommt darum kein E-REIN-01 nach [[FN-12]]. Das Bit des Elements ist aber Zustand von `e` ([[EACH-39]]), und ein Aufruf im `fn` ist E-REIN-01 ([[FN-13]]), auch in seinem eigenen Zweig:

```fuga finding=E-REIN-01@2
(defop e [] -> (List Bool) (for-each [x [1 2]] (entered?)))
(let [f (fn [c] (if c (e) [false]))]
  (f true))
```

Ruft der `fn` `e` in beiden Zweigen auf, steht der Befund an beiden Aufrufen. Laufen lässt das Modell dieses Programm nicht: `e` hat Zustand und wird an mehr als einer Stelle in Zweigen aufgerufen, und dort hält es wie in [[DEFOP-04]] am Kasten `instances` an:

```pycon
>>> facts = gather(read('(defop e [] -> (List Bool) (for-each [x [1 2]] (entered?)))\n(let [f (fn [c] (if c (e) (e)))]\n  (f true))'))
>>> [(f.code, f.line) for f in stateful_call_in_fn(facts)]
[('E-REIN-01', 2), ('E-REIN-01', 2)]
>>> several_branches(facts)
Traceback (most recent call last):
    ...
NotModelled: instances: e hat Zustand und wird an 2 Stellen aufgerufen, eine davon in einem Zweig
```

Was ein Operator an seiner Aufrufstelle liest, leitet der Prüfer am Text ab; aus einem eigenen Zweig oder Element-Körper liest er dort nichts, ob direkt oder über einen Aufruf:

```pycon
>>> program = '''(defop frisch [] -> Bool (entered?))
... (defop z [(c Bool)] -> Bool (if c (entered?) false))
... (defop k [] -> (List Bool) (for-each [x [1 2]] (entered?)))
... (defop zf [(c Bool)] -> Bool (if c (frisch) false))
... (defop kf [] -> (List Bool) (for-each [x [1 2]] (frisch)))
... (frisch)'''
>>> facts = gather(read(program))
>>> [reads_at_call(facts.top[i], facts) for i in range(5)]
['frisch: (entered?) in Zeile 1', None, None, None, None]
```

## Modell

Der Wert braucht keinen eigenen Code: Der Körper liest an der Aufrufstelle, weil jeder Aufruf eine eigene Instanz ist ([[DEFOP-03]], [[ENTER-01]]). Dass der Operator keinen Zustand hat, folgt aus [[DEFOP-19]], denn `(entered?)` außerhalb eines eigenen Zweigs legt keine Zelle an. Was er an der Aufrufstelle liest, leitet der Prüfer ab, auch durch die Aufrufe in seinem Körper, die in keinem eigenen Zweig und keinem Element-Körper stehen ([[PURE-51]], [[FN-12]]); der Weg dorthin nennt die Operatoren und das `(entered?)`. Steht der Aufruf in einem eigenen Zweig oder Element-Körper, gilt [[DEFOP-18]].

```python
def reads_at_call(defop, facts, seen=()):
    """The way from the defop to an (entered?) it reads at its call, as a text; None if there is none."""
    if id(defop) in seen:
        return None
    name = defop.items[1].text
    for e in facts.notes.get('entered', []):
        if lies_in(e.path, defop.path) and not branch_between(defop, e, facts) and not element_between(defop, e):
            return f'{name}: (entered?) in Zeile {e.line}'
    for call, callee in calls_and_names(facts):
        if lies_in(call.path, defop.path) and not branch_between(defop, call, facts) and not element_between(defop, call):
            rest = reads_at_call(callee, facts, seen + (id(defop),))
            if rest is not None:
                return f'{name}, {rest}'
    return None
```
