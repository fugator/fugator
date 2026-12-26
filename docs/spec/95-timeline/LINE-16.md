---
type: rule
id: LINE-16
title: "Die Zeit in der Quelle"
status: decided
decisions:
  - "[[ADR-0145]]"
implementation: "`clips_at` in [[95-timeline]]"
---
# LINE-16 Die Zeit in der Quelle

> Die Zeit der Quelle eines `Clip` ist `k` minus die Zeit des `Clip`, plus `:from`, wo es steht.

T11 des Pakets ([[ADR-0145]], Karte 4). Bei 5 s steht `a` bei seiner Sekunde 3, und mit `:from 0:30` bei 33:

```fuga clean value=[Ton[a@3.0]|Ton[a@33.0]]
(Video a :file "a.mp4")
(Video b :file "b.mp4")
(Video c :file "c.mp4")
(Timeline stueck
  (Track v (Clip a 0:02))
  (Track w (Clip a 0:02 :from 0:30)))
(let [k (seconds 5.0)] [(audio stueck.v k) (audio stueck.w k)])
;; @ 0 a (Video :fps 10 :duration 60.0 :size 1 1)
;; @ 0 b (Video :fps 10 :duration 60.0 :size 1 1)
;; @ 0 c (Video :fps 10 :duration 60.0 :size 1 1)
```

Hinter dem Ende der Datei zeigt ein Film sein letztes Bild, und ein Ton ist still, oder beide beginnen von vorn, wenn die Quelle `:loop true` sagt ([[FILE-03]], [[FILE-13]]):

```pycon
>>> pictures('''(Video a :file "a.mp4")
... (Video b :file "b.mp4" :loop true)
... (Timeline stueck (Track v (Clip a 0:00 :until 0:05) (Clip b 0:05)))
... (let [n (+ (prev n -1) 1)] (texture stueck.v (seconds (if (= n 0) 1.0 (if (= n 1) 4.0 7.5)))))
... ;; @ 0 a (Video :fps 10 :duration 2.0 :size 1 1)
... ;; @ 0 b (Video :fps 10 :duration 2.0 :size 1 1)''', 3)
[10.0, 19.0, 5.0]
```
