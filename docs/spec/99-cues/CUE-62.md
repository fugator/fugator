---
type: rule
id: CUE-62
title: "Ein Wert im Cue, der scheitert"
status: proposed
decisions:
  - "[[ADR-0177]]"
implementation: "`finite_or_none` in [[99-cues]] gibt dann None, und `bring` in [[CUE-25]] und `turned_to` in [[CUE-40]] tun dann nichts; den Hinweis gibt [[FAIL-37]] mit `desk_kept` in [[99-cues]]"
---
# CUE-62 Ein Wert im Cue, der scheitert

> Hat der Ausdruck, nach dem ein `Go`, ein Swap oder ein Regler einen Fader bewegen soll, keinen Wert oder, außer in einem `:default`, einen, der nicht endlich ist, geschieht an diesem Fader nichts.

Satz N1 ([[ADR-0177]]), die Antwort auf [[NR-238]]. Eine Rechnung im zweiten Cue teilt durch null: `hell` bleibt, wo es ist, und `rot` geht seinen Weg:

```fuga clean value=[0.25|0.0],[0.5|0.0],[0.5|1.0],[0.5|1.0]
(Control hell :default 0.25)
(Control rot :default 0.0)
(Cues M (Cue 1 :set {hell 0.5}) (Cue 2 :set {hell (/ 1.0 0.0) rot 1.0}))
[(control hell) (control rot)]
;; @ 0 (Go M)
;; @ 2 (Go M)
```

Ist der Fader gerade unterwegs, geht er weiter. Hier ist die Liste kürzer als gedacht, und `check` weist schon vorher darauf hin ([[FAIL-37]]):

```fuga finding=W-HINWEIS-30@2 value=0.0,0.0833333358168602,0.25,0.4166666865348816,0.5,0.5
(Control w :default 0.0)
(Cues M (Cue 1 :set {w 0.5} :fade 0.05) (Cue 2 :set {w (at! [1.0] 4)}))
(control w)
;; @ 0 (Go M)
;; @ 2 (Go M)
```

Ein Loch hat nie einen Wert ([[HOLE-01]]): Wer einen Cue schreibt, während die Show läuft, bewegt mit `{w _}` noch nichts. Das Modell hält an einem Loch in einer Deklaration an (Kasten `holes` in [[20-expressions]]).

Im Stand zählt weiter der letzte Cue, der ein Control setzt ([[CUE-20]]), auch wenn sein Wert scheitert. Zurück auf so einen Cue bleibt der Fader also stehen, und ein Sprung über ihn hinweg holt nicht nach, was ein Cue davor gesetzt hätte:

```fuga clean value=0.0,0.75,0.75,0.5,0.5
(Control w :default 0.0)
(Cues M (Cue 1 :set {w 0.5}) (Cue 2 :set {w (/ 0.0 0.0)}) (Cue 3 :set {w 0.75}))
(control w)
;; @ 0 (Go M :cue 3)
;; @ 2 (Go M :cue 2)
;; @ 4 (Go M :cue 1)
```

```fuga clean value=[0.0|0.0],[0.0|1.0],[0.0|1.0]
(Control w :default 0.0)
(Control h :default 0.0)
(Cues M (Cue 1 :set {w 0.5}) (Cue 2 :set {w (/ 0.0 0.0)}) (Cue 3 :set {h 1.0}))
[(control w) (control h)]
;; @ 0 (Go M :cue 3)
```

Geht es weiter zurück, vor den Cue, der das Control setzt, gilt [[CUE-22]] wie sonst: Es geht auf seinen `:default`, auch wenn der Cue den Fader nie bewegt hat. Was die Hand eingestellt hatte, ist dann fort:

```fuga clean value=0.25,0.75,0.75,0.25
(Control w :default 0.25)
(Cues M (Cue 1) (Cue 2 :set {w (/ 1.0 0.0)}))
(control w)
;; @ 0 w 0.75
;; @ 2 (Go M :cue 2)
;; @ 4 (Go M :cue 1)
```

Ein `:set` gilt vor dem Preset hinter `:recall` ([[CUE-19]]), auch wenn sein Wert scheitert; der Wert des Presets springt nicht ein:

```fuga clean value=0.0,0.0,0.0
(Control w :default 0.0)
(Presets Looks (Preset hell {w 0.25}))
(Cues M (Cue 1 :recall hell :set {w (/ 1.0 0.0)}))
(control w)
;; @ 0 (Go M)
```

Ist an einer Liste nur ein Element nicht endlich, fällt der ganze Wert aus, anders als in einer Zelle, wo jedes Element für sich zählt ([[FINITE-06]]): Eine Liste, von der nur ein Teil kam, wäre ein Look, den niemand geschrieben hat.

```fuga clean value=[0.0|0.0],[0.0|0.0],[0.0|0.0]
(Control wind :default [0.0 0.0])
(Cues M (Cue 1 :set {wind [0.5 (/ 1.0 0.0)]}))
(control wind)
;; @ 0 (Go M)
```

Hat ein `:default` keinen Wert, bleibt das Control stehen wie ohne einen ([[CUE-22]]). Ist er nicht endlich, gilt der neutrale Wert, wie am Anfang der Show ([[FINITE-18]]); dorthin geht es also zurück. Das Beispiel dazu steht in [[CUE-22]]:

```fuga finding=W-HINWEIS-30@1 value=_,0.5,0.5,0.5
(Control w :default (at! [1.0] 4))
(Cues M (Cue 1) (Cue 2 :set {w 0.5}))
(control w)
;; @ 0 (Go M :cue 2)
;; @ 2 (Go M :cue 1)
```

Ein Swap, nach dem der Wert scheitert, bewegt nichts; der nächste, der ihn heilt, bringt das Control auf den neuen Wert:

```pycon
>>> text = '(Control w :default 0.25) (Cues M :update-fade 0.0 (Cue 1 :set {w 0.5})) (control w)\n;; @ 0 (Go M)'
>>> over_swaps(text, 8, 2, text.replace('w 0.5', 'w (/ 1.0 0.0)'), 4, text.replace('w 0.5', 'w 0.75'))
[0.25, 0.5, 0.5, 0.5, 0.5, 0.75, 0.75, 0.75]
```

Ebenso, wo es auf den Wert einer anderen Liste zurückginge und dieser scheitert:

```fuga clean value=0.0,0.5,0.5,0.5
(Control w :default 0.0)
(Cues K (Cue 1 :set {w (/ 1.0 0.0)}))
(Cues M (Cue 1) (Cue 2 :set {w 0.5}))
(control w)
;; @ 0 (Go K)
;; @ 0 (Go M :cue 2)
;; @ 2 (Go M :cue 1)
```

Der Weg eines Reglers geht von Grenze zu Grenze ([[CUE-40]]). Fehlt eine, bewegt er nichts; ein Cue braucht sie nicht. Solange eine fehlt, sendet `show` von dem Control nichts, und erst ein Swap, der sie bringt, zeigt, wo der Fader steht:

```pycon
>>> def healed(bounds, press):
...     text = f"""(Control w :default 0.5 :range {bounds})
... (Cues M (Cue 1 :set {{w 0.75}}))
... (Bindings D (Bind (midi-cc 1) w))
... (control w)
... ;; @ 0 {press}"""
...     return over_swaps(text, 5, 2, text.replace(bounds, '[0.0 1.0]'))
>>> for bounds in ('[(at! [0.0] 4) 1.0]', '[0.0 (at! [1.0] 4)]'):
...     print(healed(bounds, 'D (midi-cc 1) 0.25'), healed(bounds, '(Go M)'))
[0.5, 0.5, 0.5, 0.5, 0.5] [0.5, 0.5, 0.5, 0.75, 0.75]
[0.5, 0.5, 0.5, 0.5, 0.5] [0.5, 0.5, 0.5, 0.75, 0.75]
```

Eine Grenze, die nicht endlich ist, meldet der Prüfer ([[SRC-34]]), außer er kann den `:default` nicht rechnen. Auch dann bewegt der Regler nichts:

```pycon
>>> text = """(Control w :default (at! [0.5] 4) :range [0.0 (/ 1.0 0.0)])
... (Bindings D (Bind (midi-cc 1) w))
... (control w)
... ;; @ 0 D (midi-cc 1) 0.25"""
>>> [f.code for f in range_without_end(gather(read(text)))]
[]
>>> [show_value(v) for v in over_swaps(text, 5, 2, text.replace('(at! [0.5] 4)', '0.5').replace('(/ 1.0 0.0)', '1.0'))]
['_', '_', '0.5', '0.5', '0.5']
```
