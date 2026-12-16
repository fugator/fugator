---
type: rule
id: EFFECT-20
title: "Ein Operator sendet an ein Ziel, das es für ihn nicht gibt"
status: decided
diagnostic: E-PORT-04
decisions:
  - "[[ADR-0071]]"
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

Welche Deklarationen Nachrichten annehmen, sagen ihre Kapitel; an einer Deklaration hält das Modell vorher an (Kasten `library` in [[20-expressions]]):

```fuga clean open=library
(Osc pult)
(defop melde [(x Int)] -> Unit
  (send x -> pult))
(melde 1)
```

Der Satz spricht nur von Operatoren. Ein `send` auf oberster Ebene an einen Namen, den nichts deklariert, geht ihn nichts an; dort hält das Modell an, weil offen ist, ob `main` solche Ports hat (Kasten `main-ports` in [[62-effects]]):

```fuga clean open=main-ports
(send 1 -> pult)
```

Holt das Programm mit `use` Namen aus einem anderen Modul, kann `pult` eine Deklaration von dort sein, die Nachrichten annimmt. Welche Namen `use` bringt, kennt das Modell nicht, und es hält an (Kasten `sources` in [[61-ports]]), wie im Körper einer Island:

```fuga clean open=sources
(use buehne)
(defop melde [(x Int)] -> Unit
  (send x -> pult))
(melde 1)
```

## Modell

Der Prüfer kennt die Ziele eines `send` aus [[62-effects]]: `show` und `system` und die Deklarationen auf oberster Ebene. Holt das Programm mit `use` Namen aus anderen Modulen, kann eine Deklaration, die Nachrichten annimmt, auch von dort kommen; welche Namen `use` bringt, kennt das Modell nicht (kern 2 Nr. 7), und es hält an einem solchen Ziel am Kasten `sources` an, wie im Körper einer Island (`island_target` in [[61-ports]]).

```python
@rule('EFFECT-20')
def operator_targets(facts):
    uses = any(is_call(tree) and tree.items[0].text == 'use' for tree in facts.top)
    for node, target in facts.notes.get('sends', []):
        if in_operator(node, facts) and target not in BUILTIN_TARGETS and not declared(target, facts):
            if uses:
                leave_open(facts, 'sources', f'send an {target} in Zeile {node.line}, vielleicht aus einem anderen Modul')
            else:
                yield Finding('E-PORT-04', node.line, f'ein Operator sendet an {target}; dieses Ziel gibt es für ihn nicht')
```

Der Operator `gehe` sendet an die Deklaration `pult`, und die Regel meldet nichts; das `send` auf oberster Ebene geht sie nichts an:

```pycon
>>> list(operator_targets(gather(read('(Osc pult)\n(defop gehe [(x Int)] -> Unit\n  (send x -> pult))\n(send 1 -> p)\n(gehe 1)'))))
[]
```
