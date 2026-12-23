---
type: rule
id: REWRITE-01
title: "Was eine Umschreibung einsetzt"
status: decided
decisions:
  - "[[ADR-0040]]"
implementation: "noch keine: Die meisten Umschreibungen löst das Modell nicht auf (Kasten `rewrites`); `every` setzt das `pulse-every` der Bibliothek ein, was immer den Namen bindet (`rewritten_every` in [[44-every-when]]); `when` setzt `(nothing)` nicht als Namen ein ([[EFFECT-18]]), `derive` und `|>` setzen keinen Namen ein ([[IFACE-07]], [[DEFOP-31]]); der Name, den `bypass` bindet, kommt in keinem Programm vor ([[57-bypass]])"
---
# REWRITE-01 Was eine Umschreibung einsetzt

> Ein Name, den eine Umschreibung einsetzt, meint immer den Operator des Kerns oder der Bibliothek, auch wo das Programm denselben Namen bindet oder definiert.

`(when c k)` steht für `(if c k (nothing))`, `(every n k)` für `(every-when (pulse-every n) k)` (kern 1.2). In `(let [nothing 5] (when c k))` meint `(nothing)` deshalb nicht die Bindung, und ein `defop` namens `pulse-every` ändert kein `every` im Programm. Eine Umschreibung "hat keine eigene Bedeutung; sie steht für Kernformen und Operatoren" (kern 1.2), nicht für Namen des Programms.

Ein Name, den die Umschreibung einsetzt, ist deshalb auch kein Vorwärtsverweis auf eine spätere Bindung desselben Namens. `check` meldet nichts, und das `every` läuft mit dem `pulse-every` der Bibliothek ([[EVERY-14]]):

```fuga clean value=1,1,1
(let [a (every 2 1)
      pulse-every 5]
  a)
```

Der Kopf einer Umschreibung selbst ist ein Name wie die der Bibliothek ([[LET-11]]).
