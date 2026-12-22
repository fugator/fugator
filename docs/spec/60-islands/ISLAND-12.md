---
type: rule
id: ISLAND-12
title: "Weitere Angaben am Kopf"
status: decided
decisions:
  - "[[ADR-0056]]"
---
# ISLAND-12 Weitere Angaben am Kopf

> Eine Island kennt außerdem `:replicate`, `:max-dt`, `:on-overrun`, `:max-catchup`, `:nan-guard`, `:resume`, `:phase`, `:size`, `:runs-on`, `:placement` und `:reanchor`; was sie bewirken, sagen andere Pakete.

Aus F1 ([[ADR-0056]]), Satz N5. Entschiedener Text nennt an einer Island `:max-dt` (E13, kern 7 Nr. 4), `:on-overrun` (E13, kern 7 Nr. 5), `:max-catchup` (Nachtrag in kern 7 Nr. 5), "`:resume true` an der Island" (kern 4.2 Nr. 4), "`:nan-guard false` an der Island" (NE 6.5 Punkt 5), `:phase` "an festen Takten" (E15) und `:size` als Bezugsgröße: "Jede Island hat eine Bezugsgröße für `(rel k)` (Standard: erster Ausgang, sonst `:size`)." (E9 Regel 12). Das Dokument des Pakets nannte `:size` nicht; [[ADR-0056]] nennt es unter „Abweichungen vom Dokument“. `:replicate`, `:runs-on`, `:placement` und `:reanchor` stehen im Korpus und stammen aus v0.2. Was `:replicate :exact` bewirkt, sagt [[ISLAND-13]], was `:resume` bewirkt, [[STORE-22]] ([[ADR-0074]]); alles andere gehört zu anderen Paketen, und das Modell hält dort an einem Kasten: `:replicate` mit einem anderen Wert, `:runs-on`, `:placement` und `:reanchor` am Kasten `cluster` (mehrere Rechner, NL), `:on-overrun` und `:max-catchup` am Kasten `overrun` in [[60-islands]], `:nan-guard` am Kasten `non-finite` in [[20-expressions]], `:phase` am Kasten `phase` in [[60-islands]], `:size` am Kasten `island-rasters` in [[67-rasters]], wo dahinter eine Größe steht, denn die Bezugsgröße einer Island außer `main` kennt das Modell nicht ([[RASTER-16]]); was dort sonst steht, melden [[RASTER-67]] und [[RASTER-68]]. Ein geschriebenes `:max-dt` hält am Kasten `time-values`, weil sein Wert eine Zeit ist; ohne Angabe gilt 100 ms ([[ISLAND-28]]). Außer an `:size` hält das Modell an, gleich was hinter dem Wort steht.

```fuga clean open=cluster
(defisland a :tick 60 :runs-on :all :out [(n Int :init 0)] (send 1 -> n))
```

```fuga clean open=overrun
(defisland a :tick 60 :on-overrun :skip :out [(n Int :init 0)] (send 1 -> n))
```

```fuga clean open=non-finite
(defisland a :tick 60 :nan-guard false :out [(n Int :init 0)] (send 1 -> n))
```

```fuga clean
(defisland a :tick 60 :resume true :out [(n Int :init 0)] (send 1 -> n))
```

```fuga clean open=time-values
(defisland a :tick 60 :max-dt 50 :out [(n Int :init 0)] (send 1 -> n))
```

```fuga clean open=island-rasters
(defisland a :tick 60 :size (pixels 640 360) :out [(n Int :init 0)] (send 1 -> n))
```

Ebenso die übrigen vier Wörter, die Werte wie im Korpus (`:placement :server`, `:reanchor {:every 10.0 :from :server}`):

```fuga clean open=overrun
(defisland a :tick 60 :max-catchup 4 :out [(n Int :init 0)] (send 1 -> n))
```

```fuga clean open=phase
(defisland a :tick 60 :phase 0.5 :out [(n Int :init 0)] (send 1 -> n))
```

```fuga clean open=cluster
(defisland a :tick 60 :placement :server :out [(n Int :init 0)] (send 1 -> n))
```

```fuga clean open=cluster
(defisland a :tick 60 :reanchor {:every 10.0 :from :server} :out [(n Int :init 0)] (send 1 -> n))
```

## Modell

Jedes dieser Wörter hält am Kasten des Pakets, das sagt, was es bewirkt; `:replicate` sagt [[ISLAND-13]], `:resume` [[STORE-22]]. An `:size` hält [[67-rasters]] an, wo dahinter eine Größe steht.

```python
ELSEWHERE = {':max-dt': 'time-values', ':on-overrun': 'overrun', ':max-catchup': 'overrun', ':nan-guard': 'non-finite',
             ':phase': 'phase', ':runs-on': 'cluster', ':placement': 'cluster', ':reanchor': 'cluster'}


def words_elsewhere(head, facts):
    for key, value in head.pairs:
        if key.text in ELSEWHERE:
            leave_open(facts, ELSEWHERE[key.text], f'{key.text} an der Island {head.name.text} in Zeile {key.line}')
```
