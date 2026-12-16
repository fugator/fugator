---
type: rule
id: EFFECT-21
title: "Ein `when`, wo keine Wirkung stehen darf"
status: decided
decisions:
  - "[[ADR-0071]]"
---
# EFFECT-21 Ein `when`, wo keine Wirkung stehen darf

> Ein `when`, wo keine Wirkung stehen darf, meldet der Prüfer mit dem Code, den eine Wirkung dort hat.

Der Satz N13 aus [[ADR-0071]]; er beantwortet [[NR-66]] mit Antwort 1, ohne Karte. Dass ein `when` dort ein Fehler ist, sagt [[EFFECT-18]]: "`(when c k)` ist `(if c k (nothing))`, hat den Typ `Unit` und steht nur, wo Wirkungen stehen dürfen." Den Code einer Wirkung je Stelle nennt der Kasten `effect-purity` in [[62-effects]]. Der Fehler kommt aus [[EFFECT-18]], nicht aus einer Wirkung; der Prüfer meldet ihn am `when`, auch wo in ihm keine Wirkung steht. Im Körper eines `fn` ist es `E-REIN-02` ([[FN-02]]):

```fuga finding=E-REIN-02@1
(let [f (fn [an] (when an (nothing)))]
  (f true))
```

Ebenso hinter `:key` ([[COLL-58]]) und in einem Delegate, auch wo er kein `fn` ist ([[COLL-30]]):

```fuga finding=E-REIN-02@1
(for-each [x [1 2] :key (do (when true (nothing)) x)]
  (prev x 0))
```

```fuga finding=E-REIN-02@2
(let [f (fn [a x] (+ a x))]
  (fold 0 [1 2] (let [u (when true (nothing))] f)))
```

Im Startwert eines `prev` ist es `E-REIN-05` ([[PREV-10]]), ebenso im `:init` eines Lesers ([[PORT-31]]):

```fuga finding=E-REIN-05@1
(let [x (prev x (do (when true (nothing)) 0))]
  x)
```

```fuga finding=E-REIN-05@3
(defisland a :tick 60 :out [(n Int)]
  (send 1 -> n))
(port a n :init (do (when true (nothing)) 1))
```

Im Körper eines Operators unter `:pure` ist es `E-REIN-06` ([[PURE-19]]), in einem Operator, der sich selbst aufruft, `E-REKURSION-01` ([[PURE-27]]), beide in Zeile 1:

```fuga finding=E-REIN-06@1
(defop p [(an Bool)] -> Unit :pure (when an (nothing)))
(p true)
```

```fuga finding=E-REKURSION-01@1
(defop r [(n Int)] -> Unit (if (< n 1) (nothing) (do (when true (nothing)) (r (- n 1)))))
(r 2)
```

In einer Methode ist es `E-FREI-01` ([[PURE-21]]), in der Instanz:

```fuga finding=E-FREI-01@2
(definterface Melde [t] (melde [(x t)] -> t))
(instance Melde Int (melde [x] (do (when true (nothing)) x)))
(melde 1)
```

Liegt das `when` an zwei solchen Stellen, meldet der Prüfer beide, wie beim Zustand ([[PURE-56]]); hier im `fn` im Körper eines Operators unter `:pure`:

```fuga finding=E-REIN-02@1,E-REIN-06@1
(defop q [] -> Int :pure (let [f (fn [] (when true (nothing)))] 1))
(q)
```

Wo Wirkungen stehen dürfen, ist dasselbe `when` bestimmt:

```fuga clean value=(),()
(let [an true]
  (when an (nothing)))
```

Steht in `k` eine Wirkung, meldet der Prüfer das `when`, und an der Wirkung hält das Modell weiter an (Kasten `effect-purity`); an `p`, das auf oberster Ebene niemand deklariert, hält es außerdem am Kasten `main-ports` an:

```pycon
>>> facts = gather(read('(let [f (fn [an] (when an (send 1 -> p)))]\n  (f true))'))
>>> [(f.code, f.line) for f in when_where_no_effect(facts)], [q.split(':')[0] for q in facts.undetermined]
([('E-REIN-02', 1)], ['main-ports', 'effect-purity'])
```

## Modell

Die Stellen sind die des Kastens `effect-purity` (`no_effect_may_stand` in [[62-effects]]), je mit ihrem Code.

```python
def effect_codes(node, facts):
    """The codes an effect has where the node lies (box effect-purity), each once."""
    fns = [f.path for f, _ in facts.notes.get('fns', [])] + facts.notes.get('delegates', [])
    fns += [each_parts(e)[1][':key'].path for e in facts.notes.get('for-eachs', []) if ':key' in each_parts(e)[1]]
    defops = [d for d, _ in facts.notes.get('defops', []) if lies_in(node.path, d.path)]
    places = [('E-REIN-02', any(lies_in(node.path, place) for place in fns)),
              ('E-REIN-05', any(lies_in(node.path, init.path) for init in reader_inits(facts))
               or any(in_start_of(node.path, p) for p in facts.notes.get('prevs', []))),
              ('E-REIN-06', any(':pure' in options_of(d) for d in defops)),
              ('E-REKURSION-01', any(recursive_calls(d, facts) for d in defops)),
              ('E-FREI-01', any(lies_in(node.path, i.path) for i in facts.notes.get('instance-forms', [])))]
    return [code for code, there in places if there]


@rule('EFFECT-21')
def when_where_no_effect(facts):
    for node in facts.notes.get('whens', []):
        for code in effect_codes(node, facts):
            yield Finding(code, node.line, 'when steht, wo keine Wirkung stehen darf (K4)')
```
