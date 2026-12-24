---
type: rule
id: SRC-24
title: ":slew nach einem Swap"
status: decided
decisions:
  - "[[ADR-0099]]"
implementation: "`slew_from` in [[SRC-24]] gibt `control_value` in [[72-sources]] den Wert, von dem `:slew` ausgeht: was `show` im Lauf zuletzt von dem Control rechnete, nach einem Swap, was sie zuletzt von dem Control desselben Namens sendete, sonst den `:default`"
---
# SRC-24 `:slew` nach einem Swap

> Nach einem Swap geht `:slew` von dem Wert aus, den `show` zuletzt von dem Control desselben Namens gesendet hat.

Aus F9, Antwort 1 ([[ADR-0099]], ohne Karte; beantwortet [[NR-99]]): `:slew` ist dafür da, dass ein Control nicht springt ([[SRC-15]]), und ein Swap mitten in der Show ändert daran nichts. Unter der anderen Antwort bräche [[ZS-26]]: Ein Swap auf dieselbe Fassung finge ein gleitendes Control wieder beim `:default` an. [[SRC-16]] gilt für den Anfang eines Laufs. Ein Control, das die neue Fassung neu bringt, hat keinen gesendeten Wert und beginnt beim `:default` ([[SRC-16]]), wie [[ZS-27]] es verlangt.

Der Swap in Tick 2 ändert den `:default` von 0.0 auf 0.5; niemand hat den Fader bewegt, er steht also auf dem neuen `:default`. `:slew 0.2` über den Bereich 0 bis 1 ist ein Schritt von 1/24 je Tick von `show`, zwei je Tick von `main`:

```fuga clean value=0.0,0.0,0.0,0.0833333358168602,0.1666666716337204,0.25,0.3333333134651184,0.4166666269302368,0.4999999403953552,0.5
(Control w :default 0.0 :range [0 1] :slew 0.2)
(control w)
;; === swap 2
(Control w :default 0.5 :range [0 1] :slew 0.2)
(control w)
```

Ändert der Swap den `:default` nicht, bleibt der Wert:

```fuga clean value=0.0,0.0,0.0,0.0 ticks=4
(Control w :default 0.0 :range [0 1] :slew 0.2)
(control w)
;; === swap 2
(Control w :default 0.0 :range [0 1] :slew 0.2)
(control w)
```

Bringt die neue Fassung das Control erst, beginnt es bei seinem `:default`; `main` liest ihn ab dem Tick des Swaps ([[PORT-29]]):

```fuga clean value=0.0,0.0,0.5,0.5,0.5 ticks=5
(Control v :default 0.0 :range [0 1] :slew 0.2)
(control v)
;; === swap 2
(Control v :default 0.0 :range [0 1] :slew 0.2)
(Control w :default 0.5 :range [0 1] :slew 0.2)
(control w)
```

Hat der Wert, den `show` vor dem Swap sandte, eine andere Art als der neue `:default`, etwa ein `Int` vor einem `Float`, hält das Modell an, wie an einem Fader einer anderen Art (Kasten `signatures` in [[20-expressions]]):

```fuga clean open=signatures ticks=5
(Control w :default 1)
(control w)
;; === swap 2
(Control w :default 0.5 :range [0 1] :slew 0.2)
(control w)
```

Fehlt dem `:default`, von dem `:slew` ausgeht, der Wert, hat auch der nächste Schritt keinen, und `show` sendet nichts; ebenso, wenn eine Grenze oder die Zeit scheitert ([[FAIL-02]]):

```fuga finding=W-HINWEIS-30@1 value=_,_,_,_
(Control c :default (at! [0.8] 3) :range [0 1] :slew 0.2)
(control c)
;; @ 1 c 0.5
```

```fuga finding=W-HINWEIS-30@1 value=0.25,0.25,0.25,0.25
(Control c :default 0.25 :range [0 1] :slew (at! [0.2] 3))
(control c)
;; @ 1 c 0.5
```

## Modell

```python
def slew_from(islands, name, start):
    """The value :slew moves from: what show computed of the control last in this run; after a swap, what it sent of
    the control of the same name last; else the :default (SRC-16)."""
    if name in islands.shown:
        return islands.shown[name]
    earlier = islands.letters.get(('show', name))
    if not earlier:
        return all_of([start])[0]
    if type(earlier[-1].value) is not type(start):
        not_modelled('signatures', f'show sandte {show_value(earlier[-1].value)} von {name}, der :default ist {show_value(start)}')
    return earlier[-1].value
```
