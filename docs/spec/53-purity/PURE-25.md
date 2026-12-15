---
type: rule
id: PURE-25
title: "Was rekursiv ist"
status: proposed
decisions:
  - "[[ADR-0042]]"
---
# PURE-25 Was rekursiv ist

> Rekursiv ist ein Operator, dessen Körper seinen eigenen Namen benutzt, als Aufruf, in einem `fn` oder als Funktionswert, und jeder Operator in einem Kreis von Aufrufen.

Der erste Satz von Z12 ([[ADR-0042]]), als Lesart vorgelegt und so bestätigt: `kern.md` 3 Nr. 6 erlaubt Rekursion nur reinen Operatoren, sagt aber nicht, was als rekursiv zählt. Die Folgen der Antwort A zu [[NR-34]] im Paket „Namen“ ([[ADR-0040]]) lassen einen Operator den Namen eines anderen benutzen, auch vor dessen Definition; so entstehen Kreise über mehrere Operatoren. Was ein rekursiver Operator darf, sagen [[PURE-26]] und [[PURE-27]].

Alle vier Operatoren sind rekursiv und rein, also erlaubt. Als Aufruf:

```fuga clean value=8
(defop hoch [(n Int)] -> Int (if (< n 1) 1 (* 2 (hoch (- n 1)))))
(hoch 3)
```

In einem `fn`:

```fuga clean value=0
(defop r [(n Int)] -> Int
  (let [f (fn [m] (r m))]
    (if (< n 1) 0 (f (- n 1)))))
(r 2)
```

Als Funktionswert:

```fuga clean value=0
(defop r [(n Int)] -> Int
  (let [g r]
    (if (< n 1) 0 (g (- n 1)))))
(r 2)
```

In einem Kreis von Aufrufen. `(gerade 4)` ergibt true; das Modell rechnet aber nur vier Aufrufe tief und hält beim fünften an (Kasten `depth` in [[53-purity]], [[PURE-30]]):

```fuga clean open=depth
(defop gerade [(n Int)] -> Bool (if (< n 1) true (ungerade (- n 1))))
(defop ungerade [(n Int)] -> Bool (if (< n 1) false (gerade (- n 1))))
(gerade 4)
```

`(gerade 2)` braucht drei Aufrufe:

```fuga clean value=true
(defop gerade [(n Int)] -> Bool (if (< n 1) true (ungerade (- n 1))))
(defop ungerade [(n Int)] -> Bool (if (< n 1) false (gerade (- n 1))))
(gerade 2)
```

## Modell

Der Prüfer sucht im Körper eines `defop` die Gebräuche eines Namens, die zu ihm zurückführen, direkt oder über andere Operatoren: als Aufruf, auch in einem `fn` im Körper, und als Funktionswert ([[52-defop]], `operator_names`). `gerade` und `ungerade` sind rekursiv, je über den Aufruf des anderen; `vier` ruft `hoch` auf, liegt aber in keinem Kreis:

```python
def recursive_calls(defop, facts):
    """The uses of a name in the body of the defop that lead back to it, as a call or as a function value, directly or
    through other defops."""
    def leads_back(callee, seen):
        if callee is defop:
            return True
        return id(callee) not in seen and any(leads_back(c, seen + (id(callee),)) for use, c in operator_names(facts)
                                              if lies_in(use.path, callee.path))
    return [use for use, callee in operator_names(facts) if lies_in(use.path, defop.path) and leads_back(callee, ())]
```

```pycon
>>> facts = gather(read('''(defop gerade [(n Int)] -> Bool (if (< n 1) true (ungerade (- n 1))))
... (defop ungerade [(n Int)] -> Bool (if (< n 1) false (gerade (- n 1))))
... (defop hoch [(n Int)] -> Int (if (< n 1) 1 (* 2 (hoch (- n 1)))))
... (defop vier [] -> Int (hoch 2))'''))
>>> [(b.name, [call.line for call in recursive_calls(node, facts)]) for node, b in facts.notes['defops']]
[('gerade', [1]), ('ungerade', [2]), ('hoch', [3]), ('vier', [])]
```

Über den bloßen Namen ohne Ende: Der Prüfer erkennt den Kreis, und das Modell hält beim fünften Aufruf an ([[PURE-30]]):

```fuga clean open=depth
(defop f [(x Int)] -> Int (let [g f] (g x)))
(f 1)
```
