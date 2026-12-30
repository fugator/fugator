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
(let [es (match (A) ((A) (port takt e)) ((B) (merge (port takt e) (port takt e))))]
  (every-when true (count es)))
```

Ein Name eines Musters steht für keine Events, wenn der Wert, auf den das `match` blickt, keine sind:

```fuga clean value=1,1,1,1
(defisland takt :tick 120 :out [(e (Events Int))] (send 1 -> e))
(let [k (match (Some 1) ((Some v) v) ((None) 0))
      n (count (port takt e))]
  (every-when true k))
```

Auch eine Zelle hält keine ([[PREV-13]]), selbst wenn ein Loch ihren Typ offen lässt:

```fuga clean value=_ unfinished=3
(defisland takt :tick 120 :out [(e (Events Int))] (send 1 -> e))
(let [es (port takt e)
      n  (prev n _)]
  (every-when (= (count es) 1) n))
```

Auch was aus einem Loch kommt, sagt nicht, dass es Events sind ([[TYPE-35]]):

```fuga clean value=_,_ unfinished=2
(Trigger tap)
(for-each [x _] (every-when (fired? tap) (count x)))
```

```fuga clean value=_,_ unfinished=2
(defisland takt :tick 60 :out [(e (Events Int))] (send 1 -> e))
(let [m (_ (port takt e))]
  (every-when true (count m)))
```

```fuga clean value=_,_ unfinished=1
(let [xs (for-each [x (prev xs _)] x)]
  (every-when true (count xs)))
```

Ein Name, der im Kreis auf sich selbst zurückführt, bringt keine Events mit; der Kreis bleibt der einzige Befund:

```fuga finding=E-KAUSAL-01@1
(let [n (if true n 1)]
  (every-when true n))
```

Wohl aber sagt es der Text daneben: Was `(or-else r es)` gibt, hat den Typ von `es`, was auch immer für `r` kommt. Das sieht das Modell nicht und hält an:

```fuga clean open=signatures unfinished=2
(defisland takt :tick 60 :out [(e (Events Int))] (send 1 -> e))
(let [m (or-else _ (port takt e))]
  (every-when true (count m)))
```

Und `:read :all` gibt Events, auch wo ein Loch ihren Typ offen lässt ([[FIND-18]]):

```fuga finding=E-TAKT-01@3 open=holes unfinished=1
(AudioIn mic :channels _)
(defisland k :tick 48000 :block 256 :out [(l Int :init 0)]
  (let [s (port mic audio :read :all)] (send (every-when true (let [q s] 1)) -> l)))
(port k l)
```

Steckt in dem Wert etwas mit Events, sieht das Modell nicht, wofür der Name steht, und hält an (Kasten `signatures` in [[20-expressions]]):

```fuga clean open=signatures
(defisland takt :tick 120 :out [(e (Events Int))] (send 1 -> e))
(match (Some (port takt e)) ((Some es) (every-when true (count es))) ((None) 0))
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

Ein Name `port`, den das Programm bindet, liest keinen Port ([[LET-08]]):

```fuga clean value=1
(let [port (fn [a] a)
      y (port 1)]
  (every-when true y))
```

Welches `tipps` gemeint ist, zeigt erst die Reparatur ([[TYPE-33]]), und nur eines gibt Events:

```fuga finding=E-NAME-02@2
(defop tipps [] -> (Events Int) (port main e :read :all))
(defop tipps [] -> (List Int) [1])
(send 1 -> e)
(every-when true (count (tipps)))
```
