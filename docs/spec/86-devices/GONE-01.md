---
type: rule
id: GONE-01
title: "Ein Ausgang, den das Programm nennt"
status: proposed
decisions:
  - "[[ADR-0168]]"
implementation: "`letting_go` in [[DEVICE-42]] und `back_to_start` in [[DEVICE-43]] lassen aus, was das Programm nennt"
---
# GONE-01 Ein Ausgang, den das Programm nennt

> Was [[DEVICE-42]] und [[DEVICE-43]] sagen, gilt nur für Ausgänge, die ein Gerät von selbst mitbringt, und nicht für einen, den ein `OscIn` oder ein `Serial` selbst nennt, gleich wie er heißt.

Antwort 1 auf [[NR-218]] ([[ADR-0168]]). Den Namen eines solchen Ausgangs wählt das Programm, oft nach dem, was die andere Seite schickt, und ein Name soll nichts anderes tun als nennen. Er behält also seinen letzten Wert wie jeder andere ([[DEVICE-40]]).

Ein Arduino misst mit einem Mikrofon den Pegel und schickt ihn über USB, und ein Licht folgt ihm. Rutscht das Kabel heraus, bleibt das Licht, wie es war:

```fuga clean value=0.0,0.5,0.5,0.5
(Serial arduino :device "COM3" :out [(level Float :init 0.0)])
(port arduino level)
;; @ 1 arduino level 0.5
;; @ 3 arduino :gone
```

Am Mikrofon des Rechners geht es aus ([[DEVICE-43]]):

```fuga clean value=0.0,0.5,0.0,0.0
(AudioIn mic)
(port mic level)
;; @ 1 mic level 0.5
;; @ 3 mic :gone
```

Wer es auch am Arduino ausgehen lassen will, fragt nach dem Gerät:

```fuga clean value=0.0,0.5,0.0,0.0
(Serial arduino :device "COM3" :out [(level Float :init 0.0)])
(if (ok? arduino) (port arduino level) 0.0)
;; @ 1 arduino level 0.5
;; @ 3 arduino :gone
```

Dasselbe gilt für `held` und `audio`, gleich von welchem Typ:

```fuga clean value=false,true,true,true
(Serial arduino :device "COM3" :out [(held Bool :init false)])
(port arduino held)
;; @ 1 arduino held true
;; @ 3 arduino :gone
```
```fuga clean value=1,2,2,2
(OscIn pult :port 9000 :out [(audio (List Float) :init [0.0])])
(count (port pult audio))
;; @ 1 pult audio (list 0.1 0.2)
;; @ 3 pult :gone
```

An einem Ausgang für Events kommt beim Verschwinden nichts dazu, auch wenn er `notes` heißt oder daneben ein `released` steht:

```fuga clean value=0,1,0,0
(OscIn klavier :port 9000 :out [(notes (Events Float))])
(count (port klavier notes))
;; @ 1 klavier notes 60.0
;; @ 3 klavier :gone
```
```fuga clean value=0,0,0,0
(OscIn pult :port 9000 :out [(held Bool :init false) (released (Events Unit))])
(count (port pult released))
;; @ 1 pult held true
;; @ 3 pult :gone
```
