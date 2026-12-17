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

Benutzt es ein Modul der Bibliothek ([[LIB-01]]), kann `pult` ein Ziel sein, das dieses Modul bringt; welche Ziele die Bibliothek außer Teil 1 hat, sagen spätere Pakete, und das Modell hält an (Kasten `library` in [[20-expressions]]):

```fuga clean open=library
(use stage)
(defop melde [(x Int)] -> Unit
  (send x -> pult))
(melde 1)
```

## Modell

Der Prüfer kennt die Ziele eines `send` aus [[62-effects]]: `show` und `system` und die Deklarationen auf oberster Ebene. Benutzt das Modul des Operators ein Modul, das nicht im Programm steht, kann eine Deklaration, die Nachrichten annimmt, auch von dort kommen, und der Prüfer meldet das Ziel nicht ([[MOD-52]]); benutzt es ein Modul der Bibliothek, hält das Modell am Ziel an, wie im Körper einer Island (`island_target`, `from_outside` und `library_may_bring` in [[61-ports]]).

```python
@rule('EFFECT-20')
def operator_targets(facts):
    for node, target in facts.notes.get('sends', []):
        if in_operator(node, facts) and target not in BUILTIN_TARGETS and not declared(target, facts):
            if library_may_bring(node, facts):
                leave_open(facts, 'library', f'das Ziel {target} in Zeile {node.line}: ein Modul der Bibliothek kann es bringen')
            elif not from_outside(node, facts):          # else the module may bring it (MOD-52)
                yield Finding('E-PORT-04', node.line, f'ein Operator sendet an {target}; dieses Ziel gibt es für ihn nicht')
```

Der Operator `gehe` sendet an die Deklaration `pult`, und die Regel meldet nichts; das `send` auf oberster Ebene geht sie nichts an:

```pycon
>>> list(operator_targets(gather(read('(Osc pult)\n(defop gehe [(x Int)] -> Unit\n  (send x -> pult))\n(send 1 -> p)\n(gehe 1)'))))
[]
```
