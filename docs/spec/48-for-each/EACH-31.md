---
type: rule
id: EACH-31
title: "Ein prev über Events ist E-ZUSTAND-01, auch in einem aufgerufenen Operator"
status: decided
decisions:
  - "[[ADR-0052]]"
implementation: "`prev_over_the_events` in [[61-ports]]"
---
# EACH-31 Ein `prev` über Events ist `E-ZUSTAND-01`, auch in einem aufgerufenen Operator

> Ein `prev` im Körper eines `for-each` über Events ist `E-ZUSTAND-01`, auch in einem Operator, den der Körper aufruft, wie `smooth` in F08, und auch mit `:key`.

Der erste Satz von Z5 ([[ADR-0052]]), zur Karte Z5, Antwort A: „jeder Zustand ist ein Fehler“. Ein `:key` ändert nichts daran, und ein Operator mit `prev` im Körper ebenso wenig. Ohne `:key` warnt der Prüfer dazu mit `W-ZUSTAND-02` ([[COLL-57]]):

```fuga finding=E-ZUSTAND-01@4,W-ZUSTAND-02@4
(Pen stift)
(defop zaehle [] -> Int (let [n (+ (prev n 0) 1)] n))
(let [pen (port stift pen)]
  (for-each [e pen] (zaehle)))
```

Mit `:key` steht nur der Fehler da; an `event-id` hält das Modell an (Kasten `event-ids` in [[75-identity]]):

```fuga finding=E-ZUSTAND-01@3 open=event-ids
(Pen stift)
(let [pen (port stift pen)]
  (for-each [e pen :key (event-id e)] (let [n (+ (prev n 0) 1)] n)))
```

F08 in `korpus/fehler` erwartet `E-ZUSTAND-01` an `(sum (for-each [n noten :key n.note] (smooth n.vel 0.1)))`.

Das Beispiel kam mit [[ADR-0080]] von [[EACH-30]]. Ein `prev` im Körper eines `for-each` über die Events eines Geräts:

```fuga finding=E-ZUSTAND-01@3,W-ZUSTAND-02@3
(Pen stift)
(let [pen (port stift pen)]
  (for-each [e pen] (let [n (+ (prev n 0) 1)] n)))
```

Kommen die Events von einer Island des Programms, ist es dasselbe:

```fuga finding=E-ZUSTAND-01@3
(defisland takt :tick 60 :out [(e (Events Int))] (send 1 -> e))
(for-each [x (port takt e) :key x]
  (prev x 0))
```

```fuga finding=E-ZUSTAND-01@2
(defisland takt :tick 60 :out [(e (Events Int))] (send 1 -> e))
(for-each [x (port takt e) :key x] (let [n (+ (prev n 0) x)] n))
```

Ohne `:key` meldet er es ebenso und warnt dazu, weil die Länge der Sammlung nicht feststeht ([[COLL-57]], [[COLL-68]]):

```fuga finding=E-ZUSTAND-01@2,W-ZUSTAND-02@2
(defisland takt :tick 60 :out [(e (Events Int))] (send 1 -> e))
(for-each [x (port takt e)] (let [n (+ (prev n 0) x)] n))
```

Einen Operator mit Zustand meldet er am Aufruf, auch wenn sein Zustand kein `prev` ist ([[EACH-32]]):

```fuga finding=E-ZUSTAND-01@4
(defisland takt :tick 60 :out [(e (Events Int))] (send 1 -> e))
(defop zaehle [] -> Int (let [n (+ (prev n 0) 1)] n))
(for-each [x (port takt e) :key x]
  (+ x (zaehle)))
```

An einem Parameter vom Typ `(Events Int)` gilt es ohne Aufruf:

```fuga finding=E-ZUSTAND-01@1
(defop vorher [(es (Events Int))] -> (Events Int) (for-each [x es :key x] (prev x 0)))
1
```

Was ein `for-each` über Events liefert, sind Events ([[EACH-03]]), auch wo seine Werte sie nicht nennen; über ihnen gilt der Satz ebenso:

```fuga finding=E-ZUSTAND-01@2
(defisland takt :tick 60 :out [(e (Events Int))] (send 1 -> e))
(for-each [x (for-each [y (port takt e)] 1) :key x] (prev x 0))
```

```fuga finding=E-ZUSTAND-01@3
(defisland takt :tick 60 :out [(e (Events Int))] (send 1 -> e))
(let [ys (for-each [y (port takt e)] 1)]
  (for-each [x ys :key x] (prev x 0)))
```

Ebenso, wo ein Zweig eines `if` Events zeigt, denn die Zweige haben zusammen einen Typ ([[TYPE-01]]), und am Eingang einer Island:

```fuga finding=E-ZUSTAND-01@2
(defisland takt :tick 60 :out [(e (Events Int))] (send 1 -> e))
(for-each [x (if true (port takt e) (merge (port takt e) (port takt e))) :key x] (prev x 0))
```

```fuga finding=E-ZUSTAND-01@3
(defisland takt :tick 60 :out [(e (Events Int))] (send 1 -> e))
(defisland zaehler :tick 60 :in [(e (Events Int) :from takt)] :out [(n Int :init 0)]
  (let [alt (for-each [x e :key x] (prev x 0))] (send (count alt) -> n)))
(port zaehler n)
```

An einem `match` liest er es wie am `if`, an einer Kette am letzten Schritt, und ein Feld sagt es mit seinem Typ:

```fuga finding=E-ZUSTAND-01@4
(defenum Wahl (Fest (n Int)) (Offen))
(defisland takt :tick 60 :out [(e (Events Int))] (send 1 -> e))
(for-each [x (match (Offen) ((Offen) (port takt e)) ((Fest n) (merge (port takt e) (port takt e)))) :key x]
  (prev x 0))
```

```fuga finding=E-ZUSTAND-01@2
(defisland takt :tick 60 :out [(e (Events Int))] (send 1 -> e))
(for-each [x (|> (port takt e) (for-each [y] 1)) :key x] (prev x 0))
```

```fuga finding=E-ZUSTAND-01@4
(defrecord Rest (es (Events Int)))
(defisland takt :tick 60 :out [(e (Events Int))] (send 1 -> e))
(let [r (Rest :es (port takt e))]
  (for-each [x r.es :key x] (prev x 0)))
```

Ebenso sagt es der Typ hinter dem Aufruf eines `fn`, der die Events von außen nimmt, denn was ein Port trägt, hat seinen Typ ([[PORT-17]]):

```fuga finding=E-ZUSTAND-01@4
(defisland takt :tick 60 :out [(e (Events Int))] (send 1 -> e))
(let [es (port takt e)
      f  (fn [] es)]
  (for-each [x (f) :key x] (prev x 0)))
```

```fuga finding=E-ZUSTAND-01@3
(defisland takt :tick 60 :out [(e (Events Int))] (send 1 -> e))
(let [f (fn [] (for-each [y (port takt e)] 1))]
  (for-each [x (f) :key x] (prev x 0)))
```

Ein `for-each` über einem anderen, das nicht so geschrieben ist, bekommt nur dessen Befund:

```fuga finding=E-FORM-03@1
(for-each [x (for-each [y] y) :key x] (prev x 0))
```

Wo weder der Text noch der Typ zeigt, ob die Sammlung Events sind, hält das Modell an, etwa hinter `merge` (Kasten `signatures` in [[20-expressions]]):

```fuga clean open=signatures
(defisland takt :tick 60 :out [(e (Events Int))] (send 1 -> e))
(for-each [x (merge (port takt e) (port takt e)) :key x] (prev x 0))
```

```fuga clean open=signatures
(defisland takt :tick 60 :out [(e (Events Int))] (send 1 -> e))
(for-each [x (for-each [y (merge (port takt e) (port takt e))] 1) :key x] (prev x 0))
```

```fuga clean open=signatures
(defisland takt :tick 60 :out [(e (Events Int))] (send 1 -> e))
(let [xs (for-each [y (merge (port takt e) (port takt e))] 1)]
  (for-each [x xs :key x] (prev x 0)))
```

Eine Liste, an die `append` Events hängt, ist eine Liste, und dort ist Zustand erlaubt:

```fuga clean value=[],[0],[1]
(defisland takt :tick 60 :out [(e (Events Int))] (send 1 -> e))
(for-each [x (append (list Int) (port takt e)) :key x] (prev x 0))
```

```fuga clean value=[0],[7|0],[7|1]
(defisland takt :tick 60 :out [(e (Events Int))] (send 1 -> e))
(for-each [x (append [7] (port takt e)) :key x] (prev x 0))
```

Ebenso ein `prev` außerhalb des Körpers:

```fuga clean value=[],[1],[2]
(defisland takt :tick 60 :out [(e (Events Int))] (send 1 -> e))
(let [n (+ (prev n -1) 1)]
  (for-each [x (port takt e)] (* x n)))
```

Ein `prev` im Körper auf einen Namen von außerhalb legt dort keinen Zustand an und ist erlaubt ([[EACH-41]]).

Über einem Loch hält das Modell nicht an: Es sagt nicht, ob es Events sind, und das ist kein Fehler ([[TYPE-35]]):

```fuga clean value=_ unfinished=1
(for-each [x _] (entered?))
```

```fuga clean value=_ unfinished=1
(for-each [x (filter _ (fn [y] true)) :key x] (prev x 0))
```

Ebenso über einem Wert, der erst aus dem Loch kommt, wie hier das Element `x`:

```fuga clean value=_,_ unfinished=1
(for-each [x _]
  (for-each [z x :key z] (prev z 0)))
```

```fuga clean value=_,_ unfinished=2
(let [n 1]
  (for-each [x _] (for-each [z x :key z] (prev z n))))
```

Auch durch eine Funktion, die ihr Argument gibt; was sie daneben noch nimmt, zählt nicht:

```fuga clean value=_,_ unfinished=2
(let [id (fn [a] a)]
  (for-each [x _] (for-each [z (id x) :key z] (prev z 0))))
```

```fuga clean value=_,_ unfinished=3
(defisland takt :tick 60 :out [(e (Events Int))] (send 1 -> e))
(let [erstes (fn [a b] a)]
  (for-each [x (erstes _ (port takt e)) :key x] (prev x 0)))
```

```fuga finding=E-ZUSTAND-01@3 unfinished=3
(defisland takt :tick 60 :out [(e (Events Int))] (send 1 -> e))
(let [zweites (fn [a b] b)]
  (for-each [x (zweites _ (port takt e)) :key x] (prev x 0)))
```

Ebenso, wo erst der Aufruf eines `fn` ein Loch bringt, denn auch dort kann eine Liste stehen:

```fuga clean unfinished=1 value=_
(let [f  (fn [] _)
      es (f)]
  (for-each [x es :key x] (prev x 0)))
```

Nimmt ein Operator der Bibliothek neben dem Loch Events, sagt der Text nicht, ob er sie weitergibt, und das Modell hält an:

```fuga clean open=signatures unfinished=2
(defisland takt :tick 60 :out [(e (Events Int))] (send 1 -> e))
(for-each [x (or-else _ (port takt e)) :key x] (prev x 0))
```

Ebenso, wo nicht ein Loch, sondern ein Operator, den das Modell nicht kennt, den Typ offen lässt:

```fuga clean open=signatures
(let [xs [] y (punkte xs)]
  (for-each [r xs :key 1] (for-each [x r.l :key x] (prev x 0))))
```

Hat ein Ausgang keinen gültigen Typ, sagt das sein eigener Befund, und über das, was ein Name von ihm liest, sagt der Prüfer nichts ([[FIND-12]]):

```fuga finding=E-TYP-03@1
(defisland takt :tick 60 :out [(e _)] (send 1 -> e))
(let [es (port takt e)]
  (for-each [x es :key x] (prev x 0)))
```

Steht das Loch woanders, sagt es über die Sammlung nichts, und das Modell hält an wie ohne es:

```fuga clean open=signatures unfinished=2
(defisland takt :tick 60 :out [(e (Events Int))] (send 1 -> e))
(let [k _
      xs (for-each [y (merge (port takt e) (port takt e))] 1)]
  (for-each [x xs :key x] (prev x 0)))
```

Ebenso wenig sind es Events, wenn `port` ein Name des Programms ist ([[LET-08]]):

```fuga finding=W-ZUSTAND-02@2
(let [port (fn [a] [a])]
  (for-each [y (port 1)] (let [s (+ (prev s 0) 1)] s)))
```
