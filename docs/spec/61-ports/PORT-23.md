---
type: rule
id: PORT-23
title: "Wo :offset steht"
status: decided
decisions:
  - "[[ADR-0056]]"
diagnostic: E-FORM-03
---
# PORT-23 Wo :offset steht

> `:offset` steht nur an Events in eine Island im Sample-Takt, mit einer ganzen Zahl von mindestens 0; anderswo, auch an einer Island im Block-Takt, meldet der Prüfer `E-FORM-03`.

Aus F8, Antwort A ([[ADR-0056]]), als Satz N20. Eine Island im Block-Takt (`:tick (block n :of f)`) ist keine Klang-Island im Sinn von E13. Was `:offset` bewirkt, sagt [[ISLAND-33]].

An einem Wert-Port (das Beispiel des Dokuments):

```fuga finding=E-FORM-03@2
(defisland a :tick 120 :out [(pegel Float :init 0.0)] (send 1.0 -> pegel))
(defisland klang :tick 48000 :block 256 :out [(m Float :init 0.0)] (send (port a pegel :offset 256) -> m))
```

In `main`, das im Bildtakt rechnet:

```fuga finding=E-FORM-03@2
(defisland takt :tick 120 :out [(e (Events Int))] (send 1 -> e))
(count (port takt e :offset 0))
```

In einer Island im Block-Takt:

```fuga finding=E-FORM-03@2
(defisland takt :tick 120 :out [(e (Events Int))] (send 1 -> e))
(defisland fx :tick (block 512 :of 48000) :out [(m Int :init 0)] (send (count (port takt e :offset 0)) -> m))
```

Eine negative Zahl:

```fuga finding=E-FORM-03@2
(defisland takt :tick 120 :out [(e (Events Int))] (send 1 -> e))
(defisland klang :tick 48000 :block 256 :out [(m Int :init 0)] (send (count (port takt e :offset -1)) -> m))
```

Gültig: `klang` zählt die Events, die bei ihm ankommen. Mit `:offset 0` kommen sie bei den Samples 256, 512, 1024 und 1280 an; `main` liest in Tick 1 den Stand von Sample 799, in Tick 2 den von Sample 1599:

```fuga clean value=0,2,4
(defisland takt :tick 120 :out [(e (Events Int))] (send 1 -> e))
(defisland klang :tick 48000 :block 256 :out [(m Int :init 0)]
  (let [s (+ (prev s 0) (count (port takt e :offset 0)))] (send s -> m)))
(port klang m)
```
