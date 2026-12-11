---
type: rule
id: PURE-14
title: "Namen aus dem Kopf einer Island"
status: proposed
source: "kern 3 Nr. 8 (NF Schritt 2, 03.12.2026)"
decisions:
  - "[[ADR-0042]]"
implementation: "kein eigener Code: Der Körper eines `defop` sieht nur seine Parameter und die Operatoren auf oberster Ebene ([[DEFOP-02]]); die Namen aus dem Kopf einer Island gelten nur in ihrem Körper ([[PORT-20]])"
---
# PURE-14 Namen aus dem Kopf einer Island

> Namen aus dem Kopf einer Island sind in einem Operator nicht sichtbar.

Der Satz steht wörtlich in `kern.md` 3 Nr. 8, und Z14 wiederholt ihn ([[ADR-0042]]). Z14 fährt fort: „Es braucht keinen eigenen Code: Der Körper sieht nur seine Parameter und die Operatoren des Programms (DEFOP-02, vorgeschlagen in PR #102), also ist ein solcher Name dort unbekannt.“ `nf-abschluss.md` Abschnitt 4 Punkt 4 sagt, wie es geht: „sie werden als Argument übergeben“.

Hier ist `tempo` im Körper von `zeichne` unbekannt, obwohl die Island, die `zeichne` aufruft, es in ihrem Kopf hat. `regler` ist keine Island des Programms, und dort hält das Modell an (Kasten `sources` in [[61-ports]]):

```fuga open=sources
(defop zeichne [] -> Float tempo)
(defisland welt :tick 60
  :in [(tempo Float :from regler)]
  (zeichne))
```

Als Argument übergeben ist es gültig:

```fuga clean open=sources
(defop zeichne [(t Float)] -> Float t)
(defisland welt :tick 60
  :in [(tempo Float :from regler)]
  (zeichne tempo))
```
