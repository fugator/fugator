---
type: rule
id: ISLAND-08
title: "Nach der Island des Senders und der Folge des Sendens"
status: proposed
decisions:
  - "[[ADR-0041]]"
implementation: "`in_order` in [[ISLAND-06]]: nach dem Namen der Island ([[ISLAND-25]]), dann nach der Sendezeit, die Nachrichten eines Ticks nach ihrer Nummer"
---
# ISLAND-08 Nach der Island des Senders und der Folge des Sendens

> Ein Tick liest seine Nachrichten nach der Island des Senders geordnet und die einer Island in der Folge des Sendens.

Aus P4 ([[ADR-0041]]), als Satz N9: Antwort 1 von [[NR-16]]. Die Folge des Sendens einer Island ist für Nachrichten aus verschiedenen Ticks die ihrer Sendezeit ([[ISLAND-02]], [[ISLAND-06]]) und für die Nachrichten eines Ticks die Folge seiner Wirkungen ([[EFFECT-14]]). Im Automaten von [[60-islands]] zählt die Nummer `n` die Nachrichten eines Ticks in dieser Folge ([[EFFECT-17]]); der Automat sieht von einem Tick nur die Nachrichten, die er an die andere Island sendet. Welche feste Kennung die Islands ordnet, fragte [[NR-46]]; [[ADR-0056]] antwortet: ihr Name ([[ISLAND-25]]).

Sendet a in Tick 0 zwei Nachrichten, gehen beide zugleich ab ([[ISLAND-07]]) und erreichen b Tick 1. Der liest sie in der Folge, in der a sie gesendet hat:

```pycon
>>> a, b = Island('a', 120, (2,)), Island('b', 120)
>>> play((a, b), (0, 0, 1, 1, 1))[-1]
('b', 1, 'begins', (a0, a0.1))
```

Die Folge kommt von der Nummer, nicht von der Reihenfolge, in der die Nachrichten ankamen:

```pycon
>>> a = Island('a', 120, (2,))
>>> m0, m1 = message(a, 0, 0), message(a, 0, 1)
>>> in_order((m1, m0)) == (m0, m1), in_order((m0, m1)) == (m0, m1)
(True, True)
```

Liest ein Tick Nachrichten aus mehreren Ticks einer Island, kommen die des früheren Ticks zuerst, und unter denen eines Ticks gilt die Folge des Sendens. b im Takt 50 liest in Tick 1 beide Nachrichten von a Tick 0 und die von a Tick 1:

```pycon
>>> a, b = Island('a', 120, (2, 1)), Island('b', 50)
>>> play((a, b), (0, 0, 0, 0, 1, 1, 1))[-1]
('b', 1, 'begins', (a0, a0.1, a1))
```
