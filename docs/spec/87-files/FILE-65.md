---
type: rule
id: FILE-65
title: "Ein neuer Inhalt kommt an wie eine Nachricht"
status: decided
decisions:
  - "[[ADR-0133]]"
implementation: "`new_content` in [[72-sources]] und `last_read` in [[FILE-43]]"
---
# FILE-65 Ein neuer Inhalt kommt an wie eine Nachricht

> Ein neuer Inhalt kommt an wie eine Nachricht.

Satz N65 zu E18 Regel 9 ([[ADR-0133]]). Zu E18 Regel 9. Jede Island sieht ihn zu ihrer Zeit ([[ISLAND-03]]), `a` mit 120 Hz einen Tick von `show` nach dem, in dem er kommt:

```fuga clean value=1,1,1,2
(File zahl :file "zahl.json" :type Int :else 1 :watch true)
(file zahl)
;; @ 4 zahl 2
```

```fuga clean value=0,2,4,5,5,5
(File zahl :file "zahl.json" :type Int :else 1 :watch true)
(defisland a :tick 120 :out [(n Int :init 0)]
  (let [k (+ (prev k 0) (if (= (file zahl) 1) 1 0))] (send k -> n)))
(port a n)
;; @ 4 zahl 2
```

Ebenso ein neuer Film und ein neues Foto; von zweien in einem Tick zählt das letzte:

```fuga clean value=4.0,4.0,2.0
(Video film :file "wal.mp4" :watch true)
(seconds (duration film))
;; @ 0 film (Video :fps 25 :duration 4.0 :size 2 1)
;; @ 3 film (Video :fps 25 :duration 1.0 :size 2 1)
;; @ 3 film (Video :fps 25 :duration 2.0 :size 2 1)
```
