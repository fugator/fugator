---
type: chapter
title: "Typen"
status: draft
date: 2026-12-10
needs:
  - "[[00-foundations]]"
  - "[[20-expressions]]"
---
# Typen

Woher ein Ausdruck seinen Typ bekommt, wo ein Typ erwartet wird und was an der Stelle eines Typs stehen darf. Die Sätze stehen in [[ADR-0036]]; welchen Typ eine Zahl hat, sagt [[ADR-0017]] ([[NUM-05]] bis [[NUM-09]]).

Das Kapitel ist noch eine Karte. Das Modell prüft keine Typen (Kasten `signatures` in [[20-expressions]]) und kennt keine eigenen Typen; die Regeln hier haben deshalb noch keinen Code. `defop` kennt es seit [[52-defop]]: An einer Signatur hält es an, wo ihm ein Typ unbekannt ist oder ein Wert nicht zum Typ passt (`signatures`), an benannten Parametern (`parameters`) und an Angaben wie `:where` (`options`). Ihre Beispiele halten fest, wo das Modell heute anhält, und ihr Text sagt, was der Satz verlangt. Wo das Modell schon rechnet, stehen die Werte da.

## Woher ein Typ kommt

![[TYPE-01]]

![[TYPE-02]]

![[TYPE-03]]

![[TYPE-04]]

![[NR-39]]

## Wo ein Typ erwartet wird

![[TYPE-05]]

![[NR-45]]

## Löcher

![[TYPE-06]]

![[TYPE-07]]

## An der Stelle eines Typs

„Typparameter“ (F5 und P1 in [[ADR-0036]]) und „Typvariable“ (Z10, `kern.md` 3 Nr. 5) meinen dasselbe: einen kleingeschriebenen Namen an der Stelle eines Typs in der Signatur eines `defop` oder Interfaces, wie `t` in `(definterface Lerp [t] …)`.

![[TYPE-08]]

![[TYPE-09]]

![[TYPE-10]]

![[TYPE-11]]

## Die Signatur eines `defop`

![[TYPE-12]]
