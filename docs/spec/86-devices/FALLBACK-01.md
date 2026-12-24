---
type: rule
id: FALLBACK-01
title: "Wo `:fallback` steht"
status: decided
decisions:
  - "[[ADR-0125]]"
implementation: "`chain_of` in [[86-devices]] liest die Kette; wo sie nicht stehen darf, sagt der Kasten `fallback`"
---
# FALLBACK-01 Wo `:fallback` steht

> `:fallback` steht an einem `Output` in der `Venue` oder an einem Eintrag unter `:in` eines Geräts der Art `DmxOut`; dahinter steht eine Kette, ein Vektor aus mindestens einem Schritt.

Satz S14a zu P14 ([[ADR-0125]]), nach `ne-abschluss.md` 6.3 Punkt 3 und 7. Die Kette sagt, was ein Ausgang zeigt, wenn nichts Neues mehr kommt: weil ein Wert fehlt, weil eine Island nicht rechnet oder weil das ganze Programm steht. Sie steht am Eintrag und nicht am Gerät, denn der sichere Wert ist je Lampe ein anderer: Der Nebel geht aus, das Notlicht geht an.

```fuga clean value=() effects=1x1[1.0]->wand size=1x1
(Venue Foyer
  (Output wand :display 1
    :fallback [:last-frame 2.0 (still "pause.png") :black]))
(output wand (generate (rel 1.0) (fn [p] 1.0)))
```

```fuga clean value=() effects=0.5->buehne.nebel
(DmxOut buehne :universe 0
  :in [(nebel    Float :at 40 :fallback [:hold 2.0 (value 0.0)])
       (notlicht Float :at 41 :fallback [:hold 5.0 (value 1.0)])])
(output buehne.nebel 0.5)
```

Das Programm sieht nicht, was die Kette tut: Kein Wert und keine Wirkung eines Ticks hängt an ihr.

An einem anderen Gerät und am `DmxOut` selbst sagt noch kein Satz, was `:fallback` heißt (Kasten `fallback` in [[86-devices]]):

```fuga clean open=fallback
(AudioOut boxen :fallback [:hold 2.0])
(ok? boxen)
```
