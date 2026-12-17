---
type: rule
id: PURE-34
title: "Wo Reinheit verlangt ist, steht der Befund, wo er entsteht"
status: decided
decisions:
  - "[[ADR-0042]]"
  - "[[ADR-0080]]"
implementation: "für den `fn`, den Startwert, `:pure`, Rekursion und Methoden im Modell ([[FN-02]], [[PREV-06]], [[PURE-10]], [[PURE-22]]); an den anderen Stellen noch nicht (Kasten `pure-places` in [[53-purity]], `library` in [[20-expressions]])"
---
# PURE-34 Wo Reinheit verlangt ist, steht der Befund, wo er entsteht

> Überall, wo Reinheit verlangt ist, steht der Befund in der Zeile der Zelle, der Wirkung oder des Gelesenen, nicht in der Zeile des Kopfs der Stelle.

Der Wortlaut steht so in [[ADR-0080]] (Karte 6) und sagt als ganzer Satz, was hier vorher stand: „So überall, wo Reinheit verlangt ist.“, aus [[ADR-0042]]. Wo die Erläuterung von Quelle oder Wortlaut spricht, meint sie diesen alten Wortlaut.

Der erste Satz der Empfehlung zu P2 ([[ADR-0042]]), ohne das Wort „Empfehlung:“ davor. „So“ zeigt auf den Satz davor: „PREV-06 (entschieden) und FN-02 (vorgeschlagen) setzen den Befund in die Zeile der Zelle, nicht an den Kopf des `fn` oder des `prev`“. Die Übersicht der kleinen Fragen gibt als Empfehlung zu P2: „wo die Zelle, die Wirkung oder das Gelesene entsteht, oder am Aufruf, der dorthin führt“, und die Karte fasst es so: „P2 Befund in der Zeile der Zelle oder am Aufruf“. Kommt es über einen Aufruf, gilt [[PURE-10]]; wo der Befund unter `:pure`, in einer Methode und bei Rekursion steht, sagen [[PURE-20]] und [[PURE-24]].

Im `fn` steht E-REIN-01 in Zeile 3, an der Zelle, nicht am Kopf des `fn` in Zeile 1. Das Modell meldet es so:

```fuga finding=E-REIN-01@3
(let [f (fn [x]
          (+ 1
             (prev x 0)))]
  (f 1))
```

Im Startwert steht E-REIN-05 in Zeile 4, nicht am `prev` in Zeile 2:

```fuga finding=E-REIN-05@4
(let [x 3
      a (prev a
              (let [b x]
                (prev b 0)))]
  a)
```

Eine Wirkung im Startwert: Der Satz verlangt E-REIN-05 am `emit` in Zeile 2. Eine Wirkung meldet das Modell noch nicht als unrein; es hält an `Warn` an, das es nicht kennt (Kasten `library` in [[20-expressions]]), und am `emit` dort (Kasten `effect-purity` in [[62-effects]]):

```fuga open=library
(let [a (prev a
              (do (emit (Warn "start")) 0))]
  a)
```

Unter `:pure` verlangt er E-REIN-06 in Zeile 3, an der Zelle, nicht am Kopf in Zeile 1:

```fuga finding=E-REIN-06@3
(defop p [(x Int)] -> Int :pure
  (+ x
     (prev x 0)))
(p 1)
```

Gelesenes, wo umgebungsfrei verlangt ist: In `Migrate` verlangt er E-FREI-01 in Zeile 4, wo `now` gelesen wird, nicht am Kopf in Zeile 2. Das Modell kennt `Migrate` nicht:

```fuga open=library
(defrecord Stroke (id Int) (born Float))
(Migrate Stroke :from 1
  (fn [alt]
    (Stroke :id alt.id :born now)))
```

In einer Methode steht E-FREI-01 in Zeile 4, wo `(entered?)` gelesen wird, nicht am Kopf der Methode in Zeile 3 und nicht am Kopf der Instanz in Zeile 2:

```fuga finding=E-FREI-01@4
(definterface Frisch [t] (frisch [(x t)] -> Int))
(instance Frisch Int
  (frisch [x]
    (if (entered?) 1 0)))
(frisch 1)
```
