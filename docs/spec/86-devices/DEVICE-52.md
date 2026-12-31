---
type: rule
id: DEVICE-52
title: "Ein Gerät, das beim Beginn fehlt"
status: decided
decisions:
  - "[[ADR-0124]]"
implementation: "`deliver` in [[72-sources]]"
---
# DEVICE-52 Ein Gerät, das beim Beginn fehlt

> Ob ein Gerät da ist, wenn das Programm beginnt, gilt ab Tick 0.

Satz N52 zu P19 ([[ADR-0124]]).

```fuga clean value=false,false,true
(Gpio knopf :pin 17)
(ok? knopf)
;; @ 0 knopf :gone
;; @ 3 knopf :back
```
```fuga clean value=true,true
(Gpio knopf :pin 17)
(ok? knopf)
;; @ 0 knopf :gone
;; @ 0 knopf :back
```

Fehlt es beim Beginn, lässt es auch nichts los:

```fuga clean value=0,0
(AudioIn mic)
(count (port mic level :read :all))
;; @ 0 mic :gone
```

Solange es weg ist, liefert es nichts, nur ein `Pen` liefert dann, was die Maus zeichnet ([[SRC-35]]); ein Drehbuch, das anderes sagt, lehnt das Werkzeug ab:

```pycon
>>> island_values('(AudioIn mic)\n(port mic level)\n;; @ 0 mic :gone\n;; @ 2 mic level 0.5', 'main', 1)
Traceback (most recent call last):
    ...
ValueError: Zeile 4: mic ist nicht da und liefert nichts
>>> island_values('(AudioIn mic)\n(port mic level)\n;; @ 1 mic :gone 1', 'main', 1)
Traceback (most recent call last):
    ...
ValueError: Zeile 3: ;; @ 1 mic :gone 1 ist keine Zeile ;; @ k des Drehbuchs
```
