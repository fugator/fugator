---
type: rule
id: PORT-22
title: ":init im Kopf ist umgebungsfrei"
status: decided
decisions:
  - "[[ADR-0056]]"
diagnostic: E-FREI-01
---
# PORT-22 :init im Kopf ist umgebungsfrei

> Ein `:init` im Kopf einer Island ist umgebungsfrei; was dort liest, Zustand hat oder wirkt, meldet der Prüfer mit `E-FREI-01`.

Aus P4 ([[ADR-0056]]), als Satz N30. Der Kopf gehört zu keinem Tick, und ein `:init` dort gilt, bevor ein Leser rechnet. [[ADR-0042]] verlangt Umgebungsfreiheit an Stellen dieser Art („Wo umgebungsfrei verlangt ist, in Methoden, `Migrate`, `:else` an Feldern und an `Stored` und in Delegates von `Test … :expect`: E-FREI-01“); der Kopf einer Island steht dort nicht, das ist die Lesart. Ein `:init` am Leser gilt dagegen wie der Startwert eines `prev`: rein, Lesen erlaubt (kern 9.1).

Das Beispiel des Dokuments: Das `:init` liest ein Control.

```fuga finding=E-FREI-01@2
(Control start :default 0.5)
(defisland a :tick 120 :out [(n Float :init (control start))] (send 1.0 -> n))
(port a n)
```

Zustand:

```fuga finding=E-FREI-01@1
(defisland a :tick 120 :out [(n Float :init (let [x (+ (prev x 0.0) 1.0)] x))] (send 1.0 -> n))
```

Rechnen ist erlaubt:

```fuga clean value=1.5,1.0,1.0
(defisland a :tick 120 :out [(n Float :init (+ 1.0 0.5))] (send 1.0 -> n))
(port a n)
```

Am Leser darf ein `:init` lesen; `main` liest in Tick 0 das Control `start` (P4):

```fuga clean value=0.5,1.0,1.0
(Control start :default 0.5)
(defisland a :tick 120 :out [(n Float)] (send 1.0 -> n))
(port a n :init (control start))
```
