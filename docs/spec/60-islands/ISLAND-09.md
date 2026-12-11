---
type: rule
id: ISLAND-09
title: "Der Kopf einer Island"
status: decided
decisions:
  - "[[ADR-0056]]"
diagnostic: E-FORM-03
---
# ISLAND-09 Der Kopf einer Island

> Der Kopf einer Island ist ihr Name und danach Paare aus einem Schlüsselwort und seinem Wert in beliebiger Folge; jedes Schlüsselwort steht höchstens einmal, und `:tick` muss dabei sein.

Aus F1 ([[ADR-0056]]), Satz N1. `kern.md` 2 Nr. 8 zeigt die Form an einem Beispiel: "`(defisland name :tick 120 :in [(n Typ :from quelle)] :out [(n Typ)] körper)`". Nach dem Kopf kommt der Körper. Die Folge der Paare trägt keine Bedeutung: Weil jedes Schlüsselwort nur einmal steht, ist ein Kopf in jeder Folge eindeutig. Welche Schlüsselwörter es gibt, sagen [[ISLAND-10]] bis [[ISLAND-13]] und [[PORT-01]]; was gegen diesen Satz verstößt, meldet der Prüfer nach [[ISLAND-14]].

Hier steht `:out` vor `:tick`. Die Island `a` sendet in jedem ihrer Ticks 1; `main` liest es ([[PORT-03]]) und hat vor der ersten Nachricht den Startwert 0 ([[PORT-06]]):

```fuga clean value=0,1,1
(defisland a :out [(n Int :init 0)] :tick 120
  (send 1 -> n))
(port a n)
```

In der Folge, in der alle Köpfe in Korpus, Probe und Szenarien stehen, ist es dieselbe Island:

```fuga clean value=0,1,1
(defisland a :tick 120 :out [(n Int :init 0)]
  (send 1 -> n))
(port a n)
```
