---
type: rule
id: CUE-59
title: "Erst die Controls, dann die Aktionen"
status: decided
decisions:
  - "[[ADR-0170]]"
implementation: "`desk_sends` in [[99-cues]] gibt erst, was die Zeilen auslösen, dann `sent_after`; die Controls sendet `show` davor ([[72-sources]])"
---
# CUE-59 Erst die Controls, dann die Aktionen

> Danach sendet `show` die Controls und dann die Aktionen in der Folge, in der sie ausgelöst sind.

Satz N59 zu P10 ([[ADR-0170]]). So findet eine Island, die auf eine Aktion wartet, die Controls schon auf ihrem neuen Stand. Unter den Aktionen kommt erst, was gleich geschieht, dann, was hinter `:then` dran ist, und das in der Folge der Drucke:

```pycon
>>> text = '''(Control w :default 0.0 :range [0 1])
... (defisland welt :tick 120 :in [(cmd (Events Int))] (count cmd))
... (Cues M
...   (Cue 1 :set {w 0.25} :do [(Send welt cmd 1) (Send welt cmd 2)] :then [(Send welt cmd 9)])
...   (Cue 2 :set {w 0.5} :do [(Send welt cmd 3)] :then [(Send welt cmd 5)]))
... (Cues L (Cue 1 :do [(Send welt cmd 4)] :then [(Send welt cmd 6)]))
... ;; @ 0 (Go L)
... ;; @ 2 (Go M)
... ;; @ 2 (Go L :cue 1)
... ;; @ 2 (Go M)'''
>>> islands = islands_of(read(text), text=text)
>>> [show_sends(islands, k) for k in range(3)][2]
[('w', 0.5), (('welt', 'cmd'), 1), (('welt', 'cmd'), 2), (('welt', 'cmd'), 4), (('welt', 'cmd'), 3), (('welt', 'cmd'), 6), (('welt', 'cmd'), 5)]
```
