---
type: rule
id: FALLBACK-02
title: "Die Schritte einer Kette"
status: decided
decisions:
  - "[[ADR-0125]]"
implementation: "`STEPS` und `chain_of` in [[86-devices]], der Befund in [[FALLBACK-12]]"
---
# FALLBACK-02 Die Schritte einer Kette

> Ein Schritt eines `Output` ist `:last-frame`, `(still datei)` oder `:black`, ein Schritt eines Eintrags `:hold` oder `(value x)`.

Satz S14b zu P14 ([[ADR-0125]]). `:last-frame` und `:hold` halten, was zuletzt kam. `(still datei)` zeigt ein Bild aus dem Projekt, `(value x)` setzt die Lampe auf `x`. `ne-abschluss.md` 6.3 skizziert an einer Lampe auch eine Szene; Szenen kennt erst die Show-Engine, und für Nebel und Notlicht genügt ein Wert.

```pycon
>>> [text_of(step) for step, lasts in chain_of(read('[:last-frame (still "pause.png") :black]')[0], 'Output')]
[':last-frame', '(still "pause.png")', ':black']
>>> [text_of(step) for step, lasts in chain_of(read('[:hold (value (* 0.5 0.5))]')[0], 'DmxOut')]
[':hold', '(value (* 0.5 0.5))']
```

Ein Schritt des einen ist keiner des anderen:

```fuga finding=E-GERAET-02@2
(Venue Foyer (Output wand :display 1
  :fallback [:hold 2.0]))
```

```fuga finding=E-GERAET-02@1
(DmxOut licht :universe 1 :in [(front Float :at 1 :fallback [:last-frame 2.0 :black])])
(ok? licht)
```
