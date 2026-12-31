---
type: rule
id: FAIL-43
title: "Der Ersatz einer Lampe scheitert nicht"
status: proposed
decisions:
  - "[[ADR-0168]]"
diagnostic: E-GERAET-02
---
# FAIL-43 Der Ersatz einer Lampe scheitert nicht

> Kann in `x` eines `(value x)` ein Aufruf scheitern oder läuft dort einer im Kreis, und fängt es kein `try` oder `catch` darin, meldet der Prüfer `E-GERAET-02`.

Antwort 3 auf [[NR-165]] ([[ADR-0168]]). `(value x)` ist, was eine Lampe leuchtet, wenn das Programm nicht mehr rechnet ([[FALLBACK-11]]). Der Ersatz für den Notfall soll nicht selbst einen brauchen, und so fällt es vor der Show auf. Ob ein Aufruf scheitern kann, sagt [[FAIL-34]]; einer, der im Kreis läuft, kann die Grenze der Tiefe erreichen ([[PURE-29]]).

Eine Nebelmaschine soll nach zwei Sekunden auf einen Wert aus einer Liste gehen, und die Liste hat ihn nicht:

```fuga finding=E-GERAET-02@2
(DmxOut buehne :universe 1 :in [(nebel Float :at 40
  :fallback [:hold 2.0 (value (at! [1.0] 3))])])
```

Mit einem `try` steht fest, was sie tut:

```fuga clean
(DmxOut buehne :universe 1 :in [(nebel Float :at 40
  :fallback [:hold 2.0 (value (try (at! [1.0] 3) :else 0.0))])])
```

Es zählt auch, was ein eigener Operator ruft:

```fuga finding=E-GERAET-02@3
(defop erster [(xs (List Float))] -> Float (first! xs))
(DmxOut buehne :universe 1 :in [(nebel Float :at 40
  :fallback [(value (erster [0.5]))])])
```

```fuga clean
(defop erster [(xs (List Float))] -> Float (try (first! xs) :else 0.0))
(DmxOut buehne :universe 1 :in [(nebel Float :at 40
  :fallback [(value (erster [0.5]))])])
```

Ob ein Kreis endet, weiß der Prüfer nicht. Er meldet ihn auch dort, wo er hier enden würde:

```fuga finding=E-GERAET-02@4
(defop halb [(n Int)] -> Float (if (< n 1) 1.0 (* 0.5 (halb (- n 1)))))
(defop viertel [] -> Float (halb 2))
(DmxOut buehne :universe 1 :in [(nebel Float :at 40
  :fallback [(value (viertel))])])
```

```fuga clean
(defop halb [(n Int)] -> Float (if (< n 1) 1.0 (* 0.5 (halb (- n 1)))))
(DmxOut buehne :universe 1 :in [(nebel Float :at 40
  :fallback [(value (try (halb 2) :else 0.0))])])
```

Auch der Kreis selbst kann es fangen:

```fuga clean
(defop halb [(n Int)] -> Float (if (< n 1) 1.0 (* 0.5 (try (halb (- n 1)) :else 0.0))))
(DmxOut buehne :universe 1 :in [(nebel Float :at 40
  :fallback [(value (halb 2))])])
```

Es zählt nur, was der Aufruf rechnet. Nennt er `k`, rechnet er dessen Vorgabe nicht ([[DEFOP-33]]), und auch sie ruft `dimmen` hier mit `:k` auf, also nicht im Kreis:

```fuga clean
(defop dimmen [(x Float) :k (k Float :default (dimmen 0.1 :k 0.2))] -> Float (* x k))
(DmxOut buehne :universe 1 :in [(nebel Float :at 40
  :fallback [(value (+ (dimmen 1.0) (dimmen 1.0 :k 0.5)))])])
```

Ohne `:k` rechnet jeder Aufruf die Vorgabe, und die ruft wieder ohne `:k` auf:

```fuga finding=E-GERAET-02@3
(defop dimmen [(x Float) :k (k Float :default (dimmen 0.1))] -> Float (* x k))
(DmxOut buehne :universe 1 :in [(nebel Float :at 40
  :fallback [(value (dimmen 1.0))])])
```

Läuft er durch eine Methode, ist es dasselbe. `teile` ruft hier `halb`, und `halb` ruft `teile`:

```fuga finding=E-GERAET-02@5
(definterface Teil [t] (teile [(x t)] -> Float))
(defop halb [(n Int)] -> Float (if (< n 1) 1.0 (* 0.5 (teile (- n 1)))))
(instance Teil Int (teile [x] (halb x)))
(DmxOut buehne :universe 1 :in [(nebel Float :at 40
  :fallback [(value (teile 2))])])
```

Ruft eine Methode die gleichnamige für einen anderen Typ, ist das kein Kreis:

```fuga clean
(definterface Teil [t] (teile [(x t)] -> Float))
(instance Teil Float (teile [x] (* 0.5 x)))
(instance Teil Int (teile [x] (teile (float x))))
(DmxOut buehne :universe 1 :in [(nebel Float :at 40
  :fallback [(value (teile 2))])])
```

Ebenso, wo erst ein Loch sagt, welche sie ruft ([[FIND-17]]):

```fuga clean unfinished=3
(definterface Teil [t] (teile [(x t)] -> Float))
(instance Teil Float (teile [x] (* 0.5 x)))
(instance Teil Int (teile [x] (teile _)))
(DmxOut buehne :universe 1 :in [(nebel Float :at 40
  :fallback [(value (teile 2))])])
```

Führt jede im Kreis, sagt kein Loch etwas anderes. Und was in einem anderen Aufruf offen ist, ändert an `(halb 2)` nichts:

```fuga finding=E-GERAET-02@5 open=holes unfinished=5
(definterface Teil [t] (teile [(x t)] -> Float))
(instance Teil Float (teile [x] (teile 1.0)))
(instance Teil Int (teile [x] (teile 1)))
(DmxOut buehne :universe 1 :in [(nebel Float :at 40
  :fallback [(value (teile _))])])
```

```fuga finding=E-GERAET-02@6 unfinished=7
(definterface Teil [t] (teile [(x t)] -> Float))
(instance Teil Float (teile [x] x))
(instance Teil Int (teile [x] (raise "nur mit Punkt")))
(defop halb [(x a)] -> Float :where [(Teil a)] (teile x))
(DmxOut buehne :universe 1 :in [(nebel Float :at 40
  :fallback [(value (halb 2))])])
(halb _)
```

Ein Ersatz, der einfach rechnet, bleibt richtig, und was anderswo im Programm scheitern kann, zählt nicht:

```fuga clean
(defop halb [(x Float)] -> Float (* 0.5 x))
(DmxOut buehne :universe 1 :in [(nebel Float :at 40
  :fallback [(value (halb 0.5))])])
(at! [1.0] 0)
```

## Modell

```python
def endless(facts):
    """Does what stands in this part of the program lead into a circle of defops and methods, where no catch lies between: a
    function(path). Where a hole leaves open which one a name leads to, each of them must (FIND-17); the default of what a
    call gives does not run (computed_at)."""
    runs = {u.path: computed_at(u, facts) for u in facts.uses}
    left = {at for at, groups in runs.items() if groups}

    def round_from(part):
        return any(lies_in(at, part) and not caught(at, part, facts) for at in left)
    while out := {at for at in left if not any(all(any(map(round_from, parts)) for parts in group) for group in runs[at])}:
        left -= out
    return round_from


@rule('FAIL-43')
def fallback_fails(facts):
    """What a lamp falls back to (NEEDED in 20-expressions; 86-devices puts it there)."""
    found, leads_round = failing(facts), endless(facts)
    for x, what in (needed for needs in NEEDED for needed in needs(facts)):
        why = [reason for q, (call, reason) in found.items() if lies_in(q, x.path) and not caught(q, x.path, facts)]
        why += ['ein Kreis von Aufrufen'] * leads_round(x.path)
        if why:
            yield Finding('E-GERAET-02', x.line, f'{what}, kann selbst scheitern: {why[0]}')
```
