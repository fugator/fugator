---
type: chapter
title: "Records und Enums"
status: draft
date: 2026-12-10
needs:
  - "[[54-types]]"
---
# Records und Enums

kern 2 Nr. 3 und 4 geben die Schreibweise: `(defrecord Dot (id Int) (pos Vec2))`, Felder ohne Vektor, und `(defenum CanvasCmd (Clear) (Erase (id StrokeId)))`, Fälle großgeschrieben. Ein Record wird nach Feldnamen gebaut, vollständig; der Payload eines Falls steht nach Position, im Muster ebenso (K1 Regel 7). Die Sätze dieses Kapitels stehen in [[ADR-0036]].

Das Kapitel ist noch eine Karte: Das Modell kennt weder `defrecord` noch `defenum`. Die Regeln haben noch keinen Code; ihre Beispiele halten fest, wo das Modell heute anhält, und ihr Text sagt, was der Satz verlangt.

## Records

![[REC-01]]

![[REC-02]]

![[REC-03]]

![[REC-04]]

## Enums

![[ENUM-01]]

![[ENUM-02]]

## Was das Modell noch nicht enthält

> [!missing] records
> `defrecord` mit seinen Feldern, der Konstruktor nach Feldnamen und der Feldpfad auf ein Feld. Die Angaben `:else` und `:was` am Feld und `:version` am Record gehören zum Hot-Swap (E17); das Modell kennt keinen Swap. Unter `defrecord` und an einem Konstruktor hält der Prüfer an wie an jedem Operator, den er nicht kennt (`library`), an einem Feldpfad bei `values`.

> [!missing] enums
> `defenum` mit seinen Fällen, mit und ohne Payload, und ihr Bau. Unter `defenum` und an einem Fall hält der Prüfer an wie an jedem Operator, den er nicht kennt (`library`). Gleiche Fallnamen in zwei Enums (H8) gehören zum Namensraum (NH).
