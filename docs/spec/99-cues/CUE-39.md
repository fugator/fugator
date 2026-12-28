---
type: rule
id: CUE-39
title: "Ein Regler am Pult"
status: decided
decisions:
  - "[[ADR-0170]]"
implementation: "`source_of` und `bind_of` in [[99-cues]] lesen die Quelle, `at_the_desk` findet zu ihr, was dahinter steht"
---
# CUE-39 Ein Regler am Pult

> `(Bind (midi-cc n) c)` hört auf den Regler `n` jedes MIDI-Geräts auf jedem Kanal.

Satz N39 zu P8 ([[ADR-0170]]). Ein Regler hat eine Nummer von 0 bis 127; wer ein bestimmtes Gerät meint, liest es mit `MidiIn` ([[DEVICE-23]]). Hier hört `w` auf den Regler 1 und `h` auf den Regler 7:

```fuga clean value=[0.0|0.0],[0.0|0.0],[0.5|0.0],[0.5|1.0],[0.5|1.0]
(Control w :default 0.0 :range [0 1])
(Control h :default 0.0 :range [0 1])
(Bindings Desk (Bind (midi-cc 1) w) (Bind (midi-cc 7) h))
[(control w) (control h)]
;; @ 2 Desk (midi-cc 1) 0.5
;; @ 4 Desk (midi-cc 7) 1.0
```

Eine Nummer, die es nicht gibt, kennt das Modell nicht, ebenso eine andere Quelle und eine Angabe mehr:

```fuga open=library
(Control w :default 0.0 :range [0 1])
(Bindings Desk (Bind (midi-cc 128) w) (Bind (midi-note 1) w) (Bind (midi-cc 1) w :as :live) (Bind (midi-cc w) w))
```

Eine Zahl schreiben nur die Ziffern 0 bis 9 ([[READ-12]]):

```fuga open=library
(Control w :default 0.0 :range [0 1])
(Bindings Desk (Bind (midi-cc ٣) w))
```

Eine Zeile des Drehbuchs mit einer Quelle, die `Desk` nicht hat, und eine mit einem Wert, den ein Regler nicht hat, lehnt das Werkzeug ab:

```pycon
>>> desk = '(Control w :default 0.0 :range [0 1])\n(Bindings Desk (Bind (midi-cc 1) w))\n'
>>> written_script(desk + ';; @ 1 Desk (midi-cc 2) 0.5', read(desk))
Traceback (most recent call last):
    ...
ValueError: Zeile 3: Desk hat keine Quelle (midi-cc 2) 0.5
>>> written_script(desk + ';; @ 1 Desk (midi-cc 1) 1.5', read(desk))
Traceback (most recent call last):
    ...
ValueError: Zeile 3: (midi-cc 1) 1.5 ist kein Druck auf eine Taste und kein Regler zwischen 0 und 1
>>> written_script(desk + ';; @ 1 (Go M', read(desk))
Traceback (most recent call last):
    ...
ValueError: Zeile 3: ;; @ 1 (Go M ist keine Zeile ;; @ k des Drehbuchs
>>> island_values(desk + ';; @ 1 (Go M)', 'main', 2)
Traceback (most recent call last):
    ...
ValueError: Zeile 3: diesen Cue gibt es nicht
```
