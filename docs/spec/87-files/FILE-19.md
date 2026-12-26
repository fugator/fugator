---
type: rule
id: FILE-19
title: "Audio, Stereo und Block"
status: decided
decisions:
  - "[[ADR-0133]]"
implementation: "`sound_where` in [[86-devices]]"
---
# FILE-19 Audio, Stereo und Block

> In einer Island, die weder im Sample-Takt läuft noch `:block` trägt, hat `(audio q t)` den Typ `Audio`, im Sample-Takt `Stereo` und mit `:tick (block n :of f)` `(Block Stereo n)`.

Satz N19 zu P8 ([[ADR-0133]]). In `main` kann man damit keine Samples rechnen, in einer Island im Takt des Tons schon. Dort ist der Ton im Modell still ([[ADR-0161]], T4), und an einem ganzen Block hält es an (Kasten `sound-types` in [[86-devices]]).

```fuga finding=E-TYP-09@4
(Video film :file "wal.mp4")
(Sound gong :file "gong.wav")
(AudioOut boxen)
(sqrt (audio film))
```

```fuga clean
(Video film :file "wal.mp4")
(Sound gong :file "gong.wav")
(AudioOut boxen)
(defisland klang :tick 48000 :block 256
  (output boxen (sqrt (audio film))))
```

```fuga clean value=0.5,0.25
(Video film :file "wal.mp4")
(defisland klang :tick 48000 :block 256 :out [(l Float :init 0.5)]
  (let [x (+ 0.25 (audio film))] (send x.left -> l)))
(port klang l)
;; @ 0 film (Video :fps 25 :duration 4.0 :size 2 1)
```

```fuga clean open=sound-types
(Video film :file "wal.mp4")
(Sound gong :file "gong.wav")
(AudioOut boxen)
(defisland klang :tick (block 256 :of 48000)
  (output boxen (audio film)))
```

Eine Island mit 120 Hz und ohne `:block` rechnet keinen Ton; dort ist es `Audio`:

```fuga clean value=1
(Video film :file "wal.mp4")
(Sound gong :file "gong.wav")
(AudioOut boxen)
(defisland bild :tick 120
  (output boxen (audio film)))
1
```

In einem Operator, den eine Island im Sample-Takt aufruft, ist es ein `Stereo`. Ruft ihn auch `main` auf, hat es zwei Typen, und das Modell hält an (Kasten `sound-types` in [[86-devices]]):

```fuga clean value=1
(Video film :file "wal.mp4")
(AudioOut boxen)
(defop ton [] -> Stereo (audio film))
(defisland klang :tick 48000 :block 256
  (output boxen (ton)))
1
```

```fuga clean open=sound-types
(Video film :file "wal.mp4")
(defop zwei [] -> Int (let [x (audio film)] 2))
(defisland klang :tick 48000 :block 256 (zwei))
(zwei)
```

Solange ihn keine Island aufruft, steht kein Typ fest, und der Prüfer meldet an ihm nichts:

```fuga clean value=1
(Video film :file "wal.mp4")
(defop samples [] -> Stereo (pan (audio film) 0.5))
(defop stimmen [] -> Audio (+ (audio film) (pan (silence) 0.5)))
1
```

Durch einen Port geht ein `Audio` wie jeder andere Wert ([[PORT-17]]); sein Startwert ist hier Stille ([[FILE-21]]):

```fuga clean ticks=2 value=(),() effects=Ton[]->boxen,Ton[gong@0.5]->boxen
(Sound gong :file "gong.wav")
(AudioOut boxen)
(defisland a :tick 60 :out [(ton Audio :init (silence))]
  (send (audio gong (seconds 0.5)) -> ton))
(output boxen (port a ton))
;; @ 0 gong (Sound :duration 1.5)
```
