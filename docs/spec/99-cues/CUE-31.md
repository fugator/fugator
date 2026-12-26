---
type: rule
id: CUE-31
title: "Derselbe Fall, ein anderer Payload"
status: decided
decisions:
  - "[[ADR-0170]]"
implementation: "`weights_at` in [[CUE-28]] nimmt für den neuen Fall den Wert, den der Cue setzt"
---
# CUE-31 Derselbe Fall, ein anderer Payload

> Setzt ein Cue denselben Fall mit einem anderen Payload, gilt der neue Payload ab dem `Go`.

Satz N31 zu W2 ([[ADR-0170]]). Zu blenden ist da nichts:

```fuga clean value=1.0,1.0,2.0,2.0
(defenum Szene (Titel String) (Leer))
(Control szene :default (Titel "Akt 1"))
(Cues M (Cue 1 :set {szene (Titel "Akt 2")} :fade 0.05))
(xfade (control szene) ((Titel t) (if (= t "Akt 2") 2.0 1.0)) ((Leer) 0.0))
;; @ 2 (Go M)
```

Blendet noch der andere Fall aus, behält er den Payload, den er hatte:

```fuga clean value=1.0,1.0,1.3333332538604736,2.0,2.6666665077209473,3.0
(defenum Bild (A Float) (B Float))
(Control bild :default (A 1.0))
(Cues M (Cue 1 :set {bild (B 3.0)} :fade 0.05))
(xfade (control bild) ((A x) x) ((B x) x))
;; @ 2 (Go M)
```
