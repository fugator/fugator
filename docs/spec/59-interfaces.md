---
type: chapter
title: "Interfaces"
status: draft
date: 2026-12-10
needs:
  - "[[54-types]]"
  - "[[56-records]]"
---
# Interfaces

kern 2 Nr. 6 gibt die Schreibweise: `(definterface Lerp [t] (lerp [(a t) (b t) (w Float)] -> t))`, `(instance Lerp Float (lerp [a b w] …))`, `(derive Lerp Look)`. `derive` schreibt Instanzen "feldweise, für eine feste Menge von Interfaces der Bibliothek (`Lerp`, `Eq`, `Hash`, `Ord`, …)" (K5). Ein generischer `defop` nennt mit `:where`, was ein Typparameter können muss (kern 2 Nr. 2). Die Sätze dieses Kapitels stehen in [[ADR-0036]].

Das Kapitel ist noch eine Karte: Das Modell kennt weder Interfaces noch Instanzen. Die Regeln haben noch keinen Code; ihre Beispiele halten fest, wo das Modell heute anhält, und ihr Text sagt, was der Satz verlangt.

## Gleichheit

![[IFACE-01]]

![[IFACE-02]]

![[NR-44]]

## `:where`

![[IFACE-03]]

## Eigene Interfaces und Instanzen

![[IFACE-04]]

![[NR-41]]

![[IFACE-05]]

## Was das Modell noch nicht enthält

> [!missing] interfaces
> `definterface`, `instance` und `derive`, `:where` an einem `defop` und welche Instanz ein Aufruf findet. Unter den drei Formen hält der Prüfer an wie an jedem Operator, den er nicht kennt (`library`), an `:where` mit dem Kasten `options` in [[52-defop]]. `=` rechnet das Modell nur zwischen zwei Zahlen gleicher Art; zwischen anderen Werten hält es an, bei `Bool` mit `signatures`, bei Strings und Keywords schon mit `values`. Die Menge der Interfaces für `derive`, `derive` für Enums, `Ord` und `Hash` gehören zu NM (K5).
