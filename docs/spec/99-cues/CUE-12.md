---
type: rule
id: CUE-12
title: "Was der Host auswertet"
status: decided
decisions:
  - "[[ADR-0170]]"
diagnostic: E-FREI-01
---
# CUE-12 Was der Host auswertet

> Die Werte in Presets und Cues, `:fade`, `:update-fade` und was eine Aktion schickt, wertet der Host außerhalb eines Ticks aus.

Satz N12 zu P5 ([[ADR-0170]]). Wie den `:default` eines Controls ([[PORT-37]]): Es rechnet, aber es liest nichts, hat keinen Zustand und wirkt nicht. Ein Preset kann also rechnen:

```fuga clean value=0.0,0.0,0.800000011920929,0.800000011920929
(Control w :default 0.0 :range [0 1])
(Cues M (Cue 1 :set {w (* 0.5 1.6)}))
(control w)
;; @ 2 (Go M)
```

Was dort liest oder Zustand hat, ist ein Fehler, an jeder der vier Stellen:

```fuga finding=E-FREI-01@4,E-FREI-01@5,E-FREI-01@6,E-FREI-01@7,E-FREI-01@8
(Control w :default 0.0 :range [0 1])
(Control h :default 0.0 :range [0 1])
(OscOut pult :address "10.0.0.5" :port 9000)
(Cues M :update-fade (control h)
  (Cue 1 :set {w (control h)})
  (Cue 2 :set {w 0.5} :fade (seconds tick-dt))
  (Cue 3 :do [(Send pult (osc "/x" (control h)))])
  (Cue 4 :set {w (let [n (+ (prev n 0.0) 0.1)] n)}))
```

## Modell

```python
@rule('CUE-12')
def desk_by_host(facts):
    for x in by_the_host(facts.top):
        if host_not_free(x, facts):
            yield Finding('E-FREI-01', x.line, f'{text_of(x)} ist nicht umgebungsfrei; das wertet der Host außerhalb eines Ticks aus')
```
