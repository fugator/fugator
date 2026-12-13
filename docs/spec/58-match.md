---
type: chapter
title: "match"
status: draft
date: 2026-12-10
needs:
  - "[[56-records]]"
---
# `match`

kern 2 Nr. 5 gibt die Schreibweise: `(match wert ((Show l) ausdruck) (_ ausdruck))`; Zweige sind Paare aus einem Muster und einem Ausdruck (W10). Was ein Muster ist, welcher Zweig gilt und was mit einem Fall geschieht, für den kein Zweig da ist, sagen die Regeln dieses Kapitels; die Sätze stehen in [[ADR-0036]]. Wie die Zweige ihren Typ bekommen, sagt [[TYPE-04]].

Das Kapitel ist noch eine Karte: Das Modell kennt `match` nicht. Die Regeln haben noch keinen Code; ihre Beispiele halten fest, wo das Modell heute anhält, und ihr Text sagt, was der Satz verlangt.

## Muster

![[MATCH-01]]

![[MATCH-02]]

![[MATCH-03]]

![[MATCH-04]]

![[MATCH-05]]

## Fehlende Fälle

![[MATCH-06]]

![[MATCH-07]]

![[MATCH-08]]

## Die Stelle eines Zweigs

![[NR-40]]

## Was das Modell noch nicht enthält

> [!missing] patterns
> `match` mit seinen Mustern: Fälle, auch geschachtelt, Namen und `_`, welcher Zweig gilt, und die Zweige, die fehlen. Unter `match` hält der Prüfer an wie an jedem Operator, den er nicht kennt (`library`).
