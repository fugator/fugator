---
type: rule
id: STEREO-60
title: "Ein Sample an einer Stelle"
status: decided
decisions:
  - "[[ADR-0161]]"
implementation: "`type_pan` und `eval_pan` in [[STEREO-47]]"
---
# STEREO-60 Ein Sample an einer Stelle

> In einer Island im Sample-Takt nimmt `pan` ein `Float`, wie eine Stimme mit einem Kanal, oder ein `Stereo`, wie eine mit zweien, und gibt ein `Stereo`.

Satz N60 zu Karte 4 ([[ADR-0161]]). Die Faktoren sagen [[STEREO-48]] und [[STEREO-49]]:

```pycon
>>> def klang(x):
...     text = f'(AudioOut boxen) (defisland klang :tick 48000 :block 256 (output boxen {x}))'
...     return str(run_until(text, 1).given['boxen'][0][1])
>>> klang('(pan 0.5 1.0)'), klang('(pan (stereo 0.5 0.25) -1.0)'), klang('(pan (stereo 0.5 0.25) 0.5)')
('(0.0 0.5)', '(0.75 0.0)', '(0.3535533845424652 0.6035534143447876)')
```

Eine Zahl ohne Punkt ist dort eine `Float`, und der Ton eines Mikrofons oder eines Films lässt sich legen wie jeder andere:

```fuga clean value=0.5,1.0
(AudioIn mic)
(Video film :file "wal.mp4")
(AudioOut boxen)
(defisland klang :tick 48000 :block 256 :out [(l Float :init 0.5)]
  (output boxen (+ (pan (port mic audio) -0.5) (pan (audio film) 0.5)))
  (let [x (pan 1 -1)] (send x.left -> l)))
(port klang l)
```

Ein `Audio` ist dort nichts, was man legen kann, und außerhalb ein Sample nicht ([[STEREO-47]]). Das gilt auch in einem Operator, den die Island aufruft:

```fuga finding=E-TYP-09@3
(defisland bild :tick 60 :out [(ton Audio :init (silence))] (send (silence) -> ton))
(defisland klang :tick 48000 :block 256 :out [(n Int :init 0)]
  (let [x (pan (port bild ton) 0.0)] (send 1 -> n)))
```

```fuga finding=E-TYP-09@3,E-TYP-09@4
(defisland bild :tick 60 :out [(ton Audio :init (silence))] (send (silence) -> ton))
(defisland klang :tick 48000 :block 256 :out [(n Int :init 0)]
  (let [x (pan (port bild ton)
               "links")]
    (send 1 -> n)))
```

```fuga finding=E-TYP-09@2
(defisland klang :tick 48000 :block 256 :out [(n Int :init 0)]
  (let [x (pan (floor-int 1.5)
               0.0)]
    (send 1 -> n)))
```

```fuga clean value=0.0,0.5
(defop rechts [(x Float)] -> Stereo (pan x 1.0))
(defisland klang :tick 48000 :block 256 :out [(audio Stereo :init (stereo 0.0 0.0))]
  (send (rechts 0.5) -> audio))
(let [x (port klang audio)] x.right)
```

```fuga finding=E-TYP-09@1
(defop rechts [(x Float)] -> Stereo (pan x 1.0))
(defisland klang :tick 48000 :block 256 :out [(audio Stereo :init (stereo 0.0 0.0))]
  (send (rechts 0.5) -> audio))
(rechts 0.5)
```

Ruft noch keine Island den Operator, sagt sein `x`, was er gibt; bei `audio` und `silence` steht auch das nicht fest ([[FILE-19]]):

```fuga clean value=1
(defop stimme [(x Audio)] -> Audio (pan x 0.5))
(defop sample [(x Float)] -> Stereo (pan x 0.5))
(defop zwei [(x Stereo)] -> Stereo (pan x 0.5))
1
```

```fuga finding=E-TYP-09@1,E-TYP-09@2
(defop stimme [(x Audio)] -> Stereo (pan x 0.5))
(defop sample [(x Float)] -> Audio (pan x 0.5))
1
```

Ein ganzer Block hat einen Typ, den das Modell nicht kennt (Kasten `sound-types` in [[86-devices]]):

```fuga clean open=sound-types
(AudioOut boxen)
(defisland klang :tick (block 256 :of 48000)
  (output boxen (pan 0.5 0.0)))
```

```fuga clean open=sound-types
(defisland klang :tick (block 256 :of 48000) :out [(n Int :init 0)]
  (let [x (pan 0.5 0.0)] (send 1 -> n)))
```
