---
type: chapter
title: "Befunde: was der Prüfer meldet, wenn mehreres zutrifft"
status: draft
date: 2026-12-22
needs:
  - "[[00-foundations]]"
  - "[[20-expressions]]"
  - "[[30-names]]"
  - "[[54-types]]"
  - "[[90-program]]"
---
# Befunde: was der Prüfer meldet, wenn mehreres zutrifft

Beim Live-Coding hat ein Programm oft mehr als einen Fehler, und das Modell kennt nicht jede Form. Dieses Kapitel sagt, welche Befunde es dann bekommt, wie viele und in welcher Zeile, soweit es für alle Teile der Sprache gilt. Die Sätze stehen in [[ADR-0109]]. Ihr Maß: eine Meldung je Fehler, in der Zeile, in der man repariert, und keine Meldung, die mit der Reparatur eines anderen Fehlers von selbst verschwindet.

Was nur einen Teil der Sprache betrifft, steht dort: die Befunde der Typen in [[54-types]], Namen und Kreise in [[30-names]], die Zeile eines Lesefehlers in [[10-reading]]. Code hat dieses Kapitel nicht. Die Sätze sagen, was die Regeln und das Gerüst der anderen Kapitel tun, und jede Notiz nennt unter `implementation`, wo.

## Ein Fehler und ein Halt

Der Prüfer kennt drei Urteile: Befund, kein Befund und „nicht bestimmt“ ([[00-foundations]]). Was gilt, wenn zwei davon in einem Programm zutreffen:

![[FIND-01]]

![[FIND-02]]

![[FIND-03]]

![[FIND-04]]

## Wie viele Befunde

![[FIND-05]]

![[FIND-06]]

## In welcher Zeile

![[FIND-07]]

![[FIND-08]]

## In einer falsch geschriebenen Form

![[FIND-09]]

![[FIND-10]]

![[FIND-11]]

![[FIND-12]]

![[FIND-13]]
