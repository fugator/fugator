---
type: rule
id: DEVICE-102
title: "AudioOut nimmt Audio"
status: decided
decisions:
  - "[[ADR-0133]]"
implementation: "`for_the_boxes` und `sound_from_elsewhere` in [[DEVICE-76]]"
---
# DEVICE-102 AudioOut nimmt Audio

> Ein Gerät der Art `AudioOut` nimmt auch `Audio`.

Satz N22 zu P8 ([[ADR-0133]]). Zu P8. So gibt `main` den Ton eines Films aus, auch über einen Operator und über `:to`:

```fuga clean value=() effects=Ton[film@1.0]->boxen
(Video film :file "wal.mp4")
(Sound gong :file "gong.wav")
(AudioOut boxen)
(output boxen (audio film (seconds 1.0)))
;; @ 0 film (Video :fps 25 :duration 4.0 :size 2 1)
;; @ 0 gong (Sound :duration 1.5)
```

```fuga clean value=() effects=Ton[film@1.0]->boxen
(Video film :file "wal.mp4")
(Sound gong :file "gong.wav")
(AudioOut boxen)
(defop spiel [(t Duration)] -> Audio (audio film t))
(output boxen (spiel (seconds 1.0)))
;; @ 0 film (Video :fps 25 :duration 4.0 :size 2 1)
;; @ 0 gong (Sound :duration 1.5)
```

```fuga clean value=1
(Video film :file "wal.mp4")
(Sound gong :file "gong.wav")
(AudioOut boxen)
(defisland bild :tick 60 :out [(ton Audio :to boxen)]
  (send (audio film) -> ton))
1
```

Samples nimmt es weiter nur aus einer Island, die im Takt des Tons rechnet ([[DEVICE-76]]), und ein `Audio` von dort ist `E-TYP-09`:

```fuga finding=E-TYP-09@5
(Video film :file "wal.mp4")
(Sound gong :file "gong.wav")
(AudioOut boxen)
(output boxen (audio film))
(output boxen 0.5)
```

```fuga finding=E-TYP-09@4
(AudioOut boxen)
(defop spiel [(a Audio)] -> Unit (output boxen a))
(defisland klang :tick 48000 :block 256 :out [(n Float :init 0.0)]
  (output boxen (port bild ton)))
(defisland bild :tick 60 :out [(ton Audio :init (silence))]
  (send (silence) -> ton))
1
```
