---
type: rule
id: PORT-01
title: "Die Einträge unter :in und :out"
status: decided
decisions:
  - "[[ADR-0056]]"
diagnostic: E-FORM-03
implementation: "`entries` und der Scanner von `defisland` in [[60-islands]] legen einen Eintrag, der nicht so geschrieben ist, zu den Formen, die [[FORM-01]] mit `E-FORM-03` meldet"
---
# PORT-01 Die Einträge unter :in und :out

> Unter `:in` und `:out` steht ein Vektor von Einträgen `(name Typ angaben…)`; ein Eingang kennt die Angaben `:from`, `:init`, `:read`, `:offset` und `:on`, ein Ausgang `:init` und `:to`.

Aus F1, Antwort A ([[ADR-0056]]), als Satz N4. Was die Angaben eines Eingangs bedeuten, sagen [[PORT-19]] und [[PORT-20]]: Er liest wie `port`, mit `:init` ([[PORT-06]]), `:read` ([[PORT-03]]) und `:offset` ([[ISLAND-33]]). `:to` nennt einen Ausgang für Bild, Ton oder Licht oder ein Gerät, das Nachrichten nimmt ([[PORT-45]]); was `:on` ist, kennt das Modell nicht (Kasten `signatures` in [[20-expressions]]). Steht unter `:in` oder `:out` etwas anderes als ein solcher Eintrag, oder an einem Eintrag eine andere Angabe, meldet der Prüfer `E-FORM-03` ([[FORM-01]]).

`b` liest den Ausgang `n` von `a` mit allen Angaben, die das Modell rechnet. Tick 0 von `b` hat noch keine Nachricht und liest den Startwert 5; `main` liest in Tick 1, was `b` in Tick 0 sendet:

```fuga clean value=0,5,1
(defisland a :tick 120 :out [(n Int :init 0)] (send 1 -> n))
(defisland b :tick 60 :in [(n Int :from a :init 5 :read :latest)] :out [(m Int :init 0)] (send n -> m))
(port b m)
```

`:farbe` ist keine Angabe eines Eingangs (das Beispiel des Dokuments):

```fuga finding=E-FORM-03@2
(defisland a :tick 120 :out [(n Int :init 0)] (send 1 -> n))
(defisland b :tick 60 :in [(n Int :from a :farbe 3)] :out [(m Int :init 0)] (send 1 -> m))
(port b m)
```

Jede Richtung hat ihre Angaben: `:from` steht nur an einem Eingang, `:to` nur an einem Ausgang:

```fuga finding=E-FORM-03@2
(defisland b :tick 60 :out [(m Int :init 0)] (send 1 -> m))
(defisland a :tick 60 :out [(n Int :init 0 :from b)] (send 1 -> n))
(port a n)
```

```fuga finding=E-FORM-03@2
(defisland b :tick 60 :out [(m Int :init 0)] (send 1 -> m))
(defisland a :tick 60 :in [(m Int :from b :to b)] :out [(n Int :init 0)] (send m -> n))
(port a n)
```

Ebenso `:read`, `:offset` und `:on`, die nur ein Eingang kennt, an einem Ausgang:

```fuga finding=E-FORM-03@1
(defisland a :tick 60 :out [(n Int :init 0 :read :all)] (send 1 -> n))
(port a n)
```

```fuga finding=E-FORM-03@1
(defisland a :tick 60 :out [(n Int :init 0 :offset 0)] (send 1 -> n))
(port a n)
```

```fuga finding=E-FORM-03@1
(defisland a :tick 60 :out [(n Int :init 0 :on :down)] (send 1 -> n))
(port a n)
```

Ein Eintrag ist eine Klammer mit Name und Typ; ein Name allein ist keiner:

```fuga finding=E-FORM-03@1
(defisland a :tick 120 :out [n] 1)
```

Die Einträge stehen in eckigen Klammern, auch ein einzelner:

```fuga finding=E-FORM-03@1
(defisland a :tick 120 :out (n Int :init 0) (send 1 -> n))
```

Runde Klammern um die Einträge sind kein Vektor:

```fuga finding=E-FORM-03@1
(defisland a :tick 120 :out ((n Int :init 0)) (send 1 -> n))
```

`:to` an einem Ausgang:

```fuga clean value=() ticks=1
(DmxOut licht :universe 1 :in [(front Float :at 1)])
(defisland a :tick 60 :out [(pegel Float :init 0.0 :to licht.front)] (send 0.5 -> pegel))
(nothing)
```

An `:on` an einem Eingang hält das Modell an:

```fuga clean open=signatures
(defisland a :tick 120 :out [(e (Events Int))] (send 1 -> e))
(defisland b :tick 60 :in [(e (Events Int) :from a :on :down)] :out [(m Int :init 0)] (send 1 -> m))
```
