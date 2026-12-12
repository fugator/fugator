---
type: rule
id: ISLAND-25
title: "Islands nach ihrem Namen geordnet"
status: decided
decisions:
  - "[[ADR-0056]]"
implementation: "`in_order` in [[ISLAND-06]] ordnet nach dem Namen der Island, in der Folge seiner Codepunkte"
---
# ISLAND-25 Islands nach ihrem Namen geordnet

> Islands werden nach ihrem Namen geordnet, in der Folge seiner Zeichen.

Aus F4 ([[ADR-0056]]), Satz N10; beantwortet [[NR-46]] mit Antwort 1. Die Folge der Zeichen ist die ihrer Codepunkte. Nach diesem Namen ordnet ein Tick die Nachrichten verschiedener Islands ([[ISLAND-08]]); die einer Island liest er in der Folge des Sendens ([[ISLAND-06]]). Der Name steht im Text, auch für `main`, `show` und `system`; wer nachrechnet, braucht nichts außer dem Programm. [[ADR-0041]] verlangte zu Antwort 1 von [[NR-16]] "eine feste Kennung je Island, die einen Swap übersteht"; der Name übersteht jeden Swap außer dem Umbenennen, und ein Umbenennen braucht nach E16 ohnehin einen Hinweis. Wer eine Island umbenennt, ändert damit die Folge, in der andere Islands lesen.

`licht` und `ton` senden mit 120 Hz Events: `licht` die Nummer ihres Ticks, `ton` dieselbe plus 100. Ein Tick, der von beiden die Ticks 0 und 1 bekommt, liest erst die von `licht`, dann die von `ton`:

```pycon
>>> licht, ton = Island('licht', 120), Island('ton', 120)
>>> in_order((message(ton, 0, 0), message(licht, 1, 0), message(ton, 1, 0), message(licht, 0, 0)))
(licht0, licht1, ton0, ton1)
```

Nach einem Swap, der `ton` in `audio` umbenennt, kommt `audio` zuerst:

```pycon
>>> licht, audio = Island('licht', 120), Island('audio', 120)
>>> in_order((message(audio, 0, 0), message(licht, 1, 0), message(audio, 1, 0), message(licht, 0, 0)))
(audio0, audio1, licht0, licht1)
```

Die Folge der Zeichen ist die ihrer Codepunkte, nicht die eines Alphabets: `B` (66) kommt vor `a` (97).

```pycon
>>> a, B = Island('a', 120), Island('B', 120)
>>> in_order((message(a, 0, 0), message(B, 0, 0)))
(B0, a0)
```
