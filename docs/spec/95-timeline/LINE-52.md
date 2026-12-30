---
type: rule
id: LINE-52
title: "Ein Ton, der rechnet"
status: decided
decisions:
  - "[[ADR-0195]]"
implementation: "`eval_audio_of` in [[LINE-18]]"
---
# LINE-52 Ein Ton, der rechnet

> An `audio` gibt der `fn` eines `Clip` den Typ, den `audio` dort hat.

Aus dem Dokument des Pakets ([[ADR-0195]]). Also `Audio` und im Sample-Takt `Stereo` ([[FILE-19]]). Musik, die an einem Regler hängt, neben einem Klang aus einer Datei, der in 2 s einblendet:

```fuga clean value=Ton[0.5*musik@0.0],Ton[0.5*musik@1.0],Ton[0.25*musik@2.0|0.0*gong@0.0],Ton[0.25*musik@3.0|0.5*gong@1.0]
(Control laut :default 0.5)
(Sound musik :file "m.wav")
(Sound gong :file "g.wav")
(Timeline stueck
  (Track ton (Clip (fn [t] (* (control laut) (audio musik t))) 0:01)
             (Clip gong 0:03 :until 0:06 :fade-in 2.0)))
(let [n (+ (prev n 0) 1)] (audio stueck.ton (seconds n)))
;; @ 0 musik (Sound :duration 100.0)
;; @ 0 gong (Sound :duration 100.0)
;; @ 2 laut 0.25
```

Ein Ton, der rechnet, blendet wie einer aus einer Datei ([[LINE-34]]):

```fuga clean value=Ton[0.25*musik@1.0]
(Sound musik :file "m.wav")
(Timeline stueck (Track ton (Clip (fn [t] (* 0.5 (audio musik t))) 0:00 :fade-in 2.0)))
(audio stueck.ton (seconds 1.0))
;; @ 0 musik (Sound :duration 100.0)
```

Eine Zahl ist kein Ton, auch wo eine Island in Samples rechnet, ist es der Ton von dort:

```fuga finding=E-TYP-09@1
(Timeline stueck (Track ton (Clip (fn [t] 1.0) 0:01)))
(audio stueck.ton (seconds 2.0))
```

```fuga clean value=1
(Sound musik :file "m.wav")
(AudioOut boxen)
(Timeline stueck (Track ton (Clip (fn [t] (* 0.5 (audio musik t))) 0:01)))
(defisland klang :tick 48000 :block 256
  (output boxen (audio stueck.ton (seconds 1.0))))
1
```
