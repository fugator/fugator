---
type: chapter
title: "Zusagen und Annahmen"
status: draft
date: 2026-12-04
needs:
  - "[[00-foundations]]"
  - "[[10-reading]]"
  - "[[20-expressions]]"
  - "[[60-islands]]"
---
# Zusagen und Annahmen

Eine Zusage ist ein Satz über alle Programme oder alle Abläufe. Sie kann scheitern, obwohl jede Regel für sich stimmt. Hier steht zu jeder der Satz und eine Funktion, die an einem einzelnen Fall sagt, ob er hält. Die Fälle legen die Treiber unter `model/drivers/` vor: alle kleinen, oder zufällige.

Eine Annahme ist ein Satz über das, was außerhalb der Regeln liegt: fremder Code, Rechner, GPU. Aus den Regeln lässt sie sich nicht zeigen; jemand löst sie ein, und sie wird gemessen. Jede Zusage nennt die Annahmen, auf denen sie ruht.

## Annahmen

![[AN-01]]

![[AN-02]]

## Zusagen

![[ZS-10]]

![[ZS-19]]
