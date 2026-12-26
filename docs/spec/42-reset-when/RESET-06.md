---
type: rule
id: RESET-06
title: "Kein :on-enter"
status: proposed
decisions:
  - "[[ADR-0150]]"
implementation: "keine Form kennt das Wort"
---
# RESET-06 Kein `:on-enter`

> `:on-enter` gibt es an keiner Form; wo Zustand beim Eintritt neu beginnen soll, steht `(reset-when (entered?) k)`.

Satz K11 ([[ADR-0150]]). Kern 1.2 nennt `:on-enter :reset` neben `:inactive :reset` als Schreibweise für `(reset-when (entered?) k)`, aber keine Form, an der es stünde. `:inactive :reset` steht an `xfade` ([[FADE-25]]) und bleibt. Ausgeschrieben beginnt der Zähler hier bei jedem Eintritt in seinen Zweig neu; im dritten Tick pausiert er:

```fuga clean value=1,2,0,1,2
(let [t (+ (prev t 0) 1)]
  (if (= t 3) 0 (reset-when (entered?) (let [n (+ (prev n 0) 1)] n))))
```

An einem Operator ist `:on-enter` eine Angabe, die er nicht hat, und an einer Form steht ein Wort zu viel; welcher Fehler das ist, sagt die Form:

```fuga finding=E-AUFRUF-01@3
(defop zaehler [] -> Int (let [n (+ (prev n 0) 1)] n))
(let [t (+ (prev t 0) 1)]
  (if (= t 3) 0 (zaehler :on-enter :reset)))
```

```fuga finding=E-FORM-03@1
(let [n (+ (prev n 0 :on-enter :reset) 1)] n)
```

```fuga finding=E-FORM-03@2
(let [t (+ (prev t 0) 1)]
  (xfade t (1 2 :on-enter :reset)))
```
