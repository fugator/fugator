---
type: rule
id: STORE-34
title: "Im Drehbuch: was vorher gespeichert war"
status: decided
decisions:
  - "[[ADR-0183]]"
implementation: "`script_line` und `lay_there` in [[72-sources]]"
---
# STORE-34 Im Drehbuch: was vorher gespeichert war

> Im Drehbuch heißt `;; @ 0 x :stored v`: Als der Lauf begann, lag unter dem Namen x der Wert v.

Satz 6 von [[ADR-0183]]. Was ein `Stored` aus einem früheren Lauf mitbringt, ist eine Eingabe wie der Stand eines Faders, und ohne die Zeile rechnet eine Aufnahme mit dem `:else` weiter als der Abend, den sie festhält ([[ZS-10]]). Eine Probe kann damit sagen: Heute beginnen wir mit 17.

```fuga clean value=17,18
(Stored besucher :type Int :else 0)
(let [v (stored besucher)]
  (Save besucher (+ v 1))
  v)
;; @ 0 besucher :stored 17
```

Der Wert hat den Typ des `Stored`; eine Zahl ohne Punkt ist ein `Float`, wo er einer ist ([[SRC-28]]). Er rechnet mit den Definitionen des Programms, wie jeder Wert des Drehbuchs:

```fuga clean value=2.0
(Stored hell :type Float :else 0.5)
(stored hell)
;; @ 0 hell :stored 2
```

```fuga clean value=2.5
(Stored hell :type Float :else 0.5)
(stored hell)
;; @ 0 hell :stored 2.5
```

```fuga clean value=[2|3]
(defrecord Lauf (nr Int))
(defop lauf [(n Int)] -> Lauf (Lauf :nr n))
(Stored laeufe :type (List Lauf) :else [])
(for-each [l (stored laeufe)] l.nr)
;; @ 0 laeufe :stored [(lauf 2) (lauf 3)]
```

Was der Wert von seinem Typ offen lässt, sagt das `Stored`:

```fuga clean value=0
(Stored laeufe :type (List Int) :else [1])
(count (stored laeufe))
;; @ 0 laeufe :stored []
```

Der Name darf auch ein früherer sein, den ein `:was` nennt ([[STORE-18]]). Liegt unter beiden etwas, gilt der eigene:

```fuga clean value=7
(Stored besuche :type Int :else 0 :was [besucher])
(stored besuche)
;; @ 0 besucher :stored 7
```

```fuga clean value=8
(Stored besuche :type Int :else 0 :was [besucher])
(stored besuche)
;; @ 0 besucher :stored 7
;; @ 0 besuche :stored 8
```

Die Zeile darf in einem Block mit Trennzeilen stehen und nennt, was vor dem ersten Lauf dort lag:

```fuga clean value=5,6,6,7
(Stored n :type Int :else 0)
(let [v (stored n)]
  (Save n (+ v 1))
  v)
;; @ 0 n :stored 5
;; === restart 2
(Stored n :type Int :else 0)
(let [v (stored n)]
  (Save n (+ v 1))
  (- v 1))
```

Wer sie anders schreibt, bekommt vom Werkzeug den Grund ([[72-sources]]): Später als am Anfang lag nichts „vorher“ da, und ein Name, den kein `Stored` der ersten Fassung und keines ihrer `:was` nennt, ist wohl verschrieben. Was unter einem Namen lag, den erst eine spätere Fassung hat, sagt noch keine Zeile. Ein Wert mit einem anderen Typ stammt aus einer früheren Fassung des Programms; was dann gilt, sagt E17 ([[STORE-14]]), und dort hält das Modell an (Kasten `shapes`):

```fuga clean open=shapes ticks=1
(Stored n :type Int :else 0)
(stored n)
;; @ 0 n :stored "viel"
```
