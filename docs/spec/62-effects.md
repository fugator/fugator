---
type: chapter
title: "Wirkungen"
status: draft
date: 2026-12-10
needs:
  - "[[30-names]]"
  - "[[60-islands]]"
---
# Wirkungen

Was eine Wirkung ist, wann sie geschieht und in welcher Folge. Ein Körper ist eine Folge von Ausdrücken; sein Wert ist der des letzten, und alle davor sind Wirkungen ([[LET-05]], [[LET-12]]). Was das für `main` heißt, sagen [[TICK-05]] und [[TICK-06]]; wie ein Tick die Nachrichten anderer Islands liest, sagt [[ISLAND-08]]. Die Sätze stehen in [[ADR-0041]].

Das Kapitel ist noch eine Karte: Das Modell kennt keine Wirkung und keinen Typ `Unit`. An einem Körper mit mehr als einem Ausdruck hält es an (Kasten `effects` in [[30-names]]), an `send`, `output`, `emit`, `nothing`, `when`, `do` und `for-each` wie an jedem Operator, den es nicht kennt (Kasten `library` in [[20-expressions]]). Die Regeln haben noch keinen Code; ihre Beispiele halten fest, wo das Modell heute anhält, und ihr Text sagt, was der Satz verlangt.

## Was eine Wirkung ist

![[EFFECT-01]]

![[EFFECT-02]]

![[EFFECT-03]]

![[EFFECT-04]]

## Wirkungen in Formen

![[EFFECT-05]]

![[EFFECT-06]]

![[EFFECT-07]]

## Wann eine Wirkung geschieht

![[EFFECT-08]]

![[EFFECT-09]]

![[EFFECT-10]]

![[EFFECT-11]]

![[EFFECT-12]]

![[EFFECT-13]]

## Die Folge der Wirkungen

Die Wirkungen eines Ticks einer Island bilden eine Folge (P6 in [[ADR-0041]]). Bei jeder Wiederholung ergibt ein Tick dieselben Wirkungen in derselben Folge ([[ZS-10]]).

![[EFFECT-14]]

![[EFFECT-15]]

![[EFFECT-16]]

![[EFFECT-17]]

## Was das Modell noch nicht enthält

> [!missing] effect-sequence
> Die Folge der Wirkungen eines Ticks und ihre Nummern. Ein Beispiel hält heute nur den Wert des letzten Ausdrucks von `main` fest. Die Folge der Wirkungen je Tick bekommt mit dem Bau ein eigenes Attribut am `fuga`-Block, als Vorschlag zum Prüfwerkzeug (P1 in [[ADR-0041]]; AGENTS.md Regel 18).
