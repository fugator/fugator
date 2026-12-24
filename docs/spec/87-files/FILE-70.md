---
type: rule
id: FILE-70
title: "`ready?` an einer Quelle"
status: decided
decisions:
  - "[[ADR-0133]]"
implementation: "`since_heard` in [[86-devices]]"
---
# FILE-70 `ready?` an einer Quelle

> `(ready? q)` ist an ihr wahr, sobald ein Inhalt geladen ist.

Satz N70 zu P14 ([[ADR-0133]]). Es bleibt wahr, auch wenn die Datei verschwindet:

```fuga clean value=false,false,false,true,true
(File a :file "a.json" :type Int :else 1 :watch true)
(ready? a)
;; @ 2 a :unreadable
;; @ 4 a 2
;; @ 6 a :gone
```

```fuga clean value=true,true
(Sound gong :file "gong.wav" :watch true)
(ready? gong)
;; @ 0 gong (Sound :duration 1.5)
;; @ 2 gong :gone
```

An einem `Video` und einem `Sound` sagt es, dass der Host sofort spielen kann. Fehlt eine Datei oder ist sie nicht zu lesen, war noch nichts geladen:

```fuga clean value=false
(Image logo :file "logo.png")
(ready? logo)
```

Eine Island im Sample-Takt sieht einen neuen Inhalt mit dem nächsten Block ([[FILE-65]]), nicht erst einen Block später wie ein Event ([[DEVICE-46]]):

```pycon
>>> text = """(File a :file "a.json" :type Int :else 1 :watch true)
... (defisland klang :tick 48000 :block 256 :out [(n Int :init 0)] (send (if (ready? a) 1 0) -> n))
... 0
... ;; @ 1 a 2"""
>>> [e[0][1] for v, e in run_islands(read(text), 'klang', 700, text=text)].index(1)
512
```
