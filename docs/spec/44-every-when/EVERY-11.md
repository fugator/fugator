---
type: rule
id: EVERY-11
title: "Was als Lesen von Events zählt"
status: decided
decisions:
  - "[[ADR-0056]]"
diagnostic: E-TAKT-01
implementation: "`events_in_every_when` in [[61-ports]]: ein Leser von Events oder ein Name, der für Events steht, im Körper, in einem Operator, den er aufruft, oder in einer Funktion, deren Namen er liest"
---
# EVERY-11 Was als Lesen von Events zählt

> Ein Wert vom Typ Events, im Körper eines `every-when` gelesen, ist `E-TAKT-01`: vom Port, aus einem Eingang, über einen aufgerufenen Operator (F30), über eine Funktion, die Events liest oder einfängt (F31), und als Name, der außen gebunden ist. Was außen mit `gather` gesammelt oder zu einem Wert ohne Events gerechnet ist, darf hinein (G05).

Aus Z13 ([[ADR-0056]]), mit kern 7 Nr. 9 und seinem Nachtrag ([[EVERY-09]], [[EVERY-10]]) und E14 („außen sammeln, `gather`“). Dass ein außen gebundener Name dazugehört, ist eine Lesart: Er trüge nur die Events des laufenden Ticks hinein, und die Events zwischen zwei Läufen gingen verloren.

Vom Port und als Name, der außen gebunden ist (die Beispiele des Dokuments):

```fuga finding=E-TAKT-01@2
(defisland ohr :tick 120 :out [(beat (Events Float)) (pegel Float :init 0.0)] (send 0.0 -> pegel))
(every-when true (count (port ohr beat)))
```

```fuga finding=E-TAKT-01@3
(defisland ohr :tick 120 :out [(beat (Events Float)) (pegel Float :init 0.0)] (send 0.0 -> pegel))
(let [b (port ohr beat)]
  (every-when true (count b)))
```

Der Name steht für Events, wenn ein Zweig eines `if` oder eines `match` sie gibt:

```fuga finding=E-TAKT-01@4
(defisland takt :tick 120 :out [(e (Events Int))] (send 1 -> e))
(defenum Phase (A) (B))
(let [es (match (A) ((A) (port takt e)) ((B) (port takt e)))]
  (every-when true (count es)))
```

```fuga finding=E-TAKT-01@4
(defisland takt :tick 120 :out [(e (Events Int))] (send 1 -> e))
(defenum Phase (A) (B))
(let [es (match (A) ((A) (merge (port takt e) (port takt e))) ((B) (port takt e)))]
  (every-when true (count es)))
```

Aus einem Eingang:

```fuga finding=E-TAKT-01@3
(defisland ohr :tick 120 :out [(beat (Events Float)) (pegel Float :init 0.0)] (send 0.0 -> pegel))
(defisland zaehler :tick 60 :in [(beat (Events Float) :from ohr)] :out [(n Int :init 0)]
  (send (every-when true (count beat)) -> n))
```

Zu einem Wert ohne Events gerechnet:

```fuga clean value=0,2,2
(defisland ohr :tick 120 :out [(beat (Events Float))] (send 1.0 -> beat))
(let [n (count (port ohr beat))]
  (every-when true n))
```
