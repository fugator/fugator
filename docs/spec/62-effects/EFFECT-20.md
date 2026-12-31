---
type: rule
id: EFFECT-20
title: "Ein Operator sendet an ein Ziel, das es für ihn nicht gibt"
status: decided
diagnostic: E-PORT-04
decisions:
  - "[[ADR-0071]]"
  - "[[ADR-0088]]"
---
# EFFECT-20 Ein Operator sendet an ein Ziel, das es für ihn nicht gibt

> Sendet ein Operator an etwas anderes als eine Deklaration, die Nachrichten annimmt, `show` oder `system`, meldet der Prüfer `E-PORT-04`.

Der Satz N3 aus [[ADR-0071]]; er beantwortet [[NR-65]] mit Antwort 1 (Karte 5). Welche Ziele ein Operator hat, sagt [[EFFECT-07]]; den Code gibt im Körper einer Island [[PORT-15]]. `pult` deklariert nichts:

```fuga finding=E-PORT-04@2
(defop melde [(x Int)] -> Unit
  (send x -> pult))
(melde 1)
```

Den Port der Island, in der er läuft, sieht ein Operator nicht ([[EFFECT-07]]); auch dorthin zu senden ist `E-PORT-04`:

```fuga finding=E-PORT-04@2
(defop melde [(x Float)] -> Unit
  (send x -> level))
(defisland ohr :tick 60 :out [(level Float)]
  (melde 0.5))
```

An `system` sendet ein Operator; was `system` annimmt, kennt das Modell nicht, und es hält an (Kasten `builtin-targets` in [[62-effects]]):

```fuga clean open=builtin-targets
(defop melde [(x Int)] -> Unit
  (send x -> system))
(melde 1)
```

Welche Deklarationen Nachrichten annehmen, sagt [[86-devices]]. An ein `OscOut` sendet ein Operator, an ein Control nicht:

```fuga clean value=() effects=/melde[1]->pult
(OscOut pult :address "10.0.0.5" :port 53000)
(defop melde [(x Int)] -> Unit
  (send (osc "/melde" x) -> pult))
(melde 1)
```

```fuga finding=E-PORT-04@3
(Control pult :default 0.5)
(defop melde [(x Int)] -> Unit
  (send x -> pult))
(melde 1)
```

An einer Art, die das Modell nicht kennt, hält es an (Kasten `library` in [[20-expressions]]):

```fuga clean open=library
(Osc pult)
(defop melde [(x Int)] -> Unit
  (send x -> pult))
(melde 1)
```

Der Satz spricht nur von Operatoren. Ein `send` auf oberster Ebene an einen Namen, den nichts deklariert, geht ihn nichts an; dort ist das Ziel ein Ausgang von `main` ([[PORT-32]]):

```fuga clean value=() effects=1->pult
(send 1 -> pult)
```

Benutzt das Modul ein Modul, das weder im Programm steht noch zur Bibliothek gehört, ist das `use` `E-MODUL-01` ([[MOD-46]]), und `pult` meldet der Prüfer nicht, wie im Körper einer Island ([[MOD-52]]):

```fuga finding=E-MODUL-01@1
(use buehne)
(defop melde [(x Int)] -> Unit
  (send x -> pult))
(melde 1)
```

Ein Modul der Bibliothek ([[LIB-01]]) bringt ohne `:as` keinen Namen ([[MOD-06]]); der Prüfer meldet `pult` wie ohne `use`:

```fuga finding=E-PORT-04@3
(use stage)
(defop melde [(x Int)] -> Unit
  (send x -> pult))
(melde 1)
```

Trägt ein anderes Modul einen `defop` `x`, den dieses hier nicht sieht, meldet der Prüfer das Ziel `x` wie jedes andere; das erste `x` ist der Parameter ([[MOD-13]]):

```fuga finding=E-PORT-04@2
(use m :as teile)
(defop melde [(x Int)] -> Unit (send x -> x))
(melde 1)
;; ---
(module m)
(defop x [] -> Int 2)
```

## Modell

Der Prüfer kennt die Ziele eines `send` aus [[62-effects]]: `show` und `system` und die Deklarationen auf oberster Ebene. Benutzt das Modul des Operators ein Modul, das nicht im Programm steht, kann eine Deklaration, die Nachrichten annimmt, auch von dort kommen, und der Prüfer meldet das Ziel nicht ([[MOD-52]]), wie im Körper einer Island (`island_target` und `from_outside` in [[61-ports]]).

```python
@rule('EFFECT-20')
def operator_targets(facts):
    for node, target in facts.notes.get('sends', []):
        if in_operator(node, facts) and target not in BUILTIN_TARGETS and not declared(target, facts):
            if not from_outside(node, target, facts):    # else the module may bring it (MOD-52)
                yield Finding('E-PORT-04', node.line, NO_ISLAND.format(target) if target in written_islands(facts.top) else
                              f'ein Operator sendet an {target}; dieses Ziel gibt es für ihn nicht')
    for node, target in sends_to_none(facts, 'defop'):
        yield Finding('E-PORT-04', node.line, f'{target} nimmt keine Nachrichten')
```

Der Operator `gehe` sendet an die Deklaration `pult`, und die Regel meldet nichts; das `send` auf oberster Ebene geht sie nichts an:

```pycon
>>> list(operator_targets(gather(read('(Osc pult)\n(defop gehe [(x Int)] -> Unit\n  (send x -> pult))\n(send 1 -> p)\n(gehe 1)'))))
[]
```
