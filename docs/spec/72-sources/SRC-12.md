---
type: rule
id: SRC-12
title: "Ein :default außerhalb von :range"
status: decided
decisions:
  - "[[ADR-0090]]"
diagnostic: E-QUELLE-01
---
# SRC-12 Ein `:default` außerhalb von `:range`

> Liegt der `:default` eines Controls außerhalb seines `:range`, meldet der Prüfer `E-QUELLE-01`.

Aus P4 ([[ADR-0090]]), als Satz N12. Den `:default` und die Grenzen rechnet der Prüfer, wo ihre Typen passen und nichts liest ([[PORT-37]], [[PORT-38]]); `numbers_of` in [[72-sources]]. Im Korpus liegt kein `:default` außerhalb seines Bereichs.

```fuga finding=E-QUELLE-01@1
(Control hell :default 1.5 :range [0 1])
```

Der `:default` ist ein Ausdruck, der nur rechnet; 1.5 liegt außerhalb:

```fuga finding=E-QUELLE-01@1
(Control hell :default (* 2.0 0.75) :range [0 1])
```

Auch durch eine Methode, einen Operator oder ein eigenes Rechenzeichen:

```fuga finding=E-QUELLE-01@3
(definterface Mehr [t] (mehr [(x t)] -> Int))
(instance Mehr Int (mehr [x] (+ x 1)))
(Control hell :default (mehr 1) :range [0 1])
```

```fuga finding=E-QUELLE-01@4
(defrecord Lampe (watt Float))
(defop + [(a Lampe) (b Lampe)] -> Lampe (Lampe :watt (+ a.watt b.watt)))
(defop anteil [(a Lampe)] -> Float (/ a.watt 100.0))
(Control hell :default (anteil (+ (Lampe :watt 60.0) (Lampe :watt 75.0))) :range [0 1])
```

Auch, wo eine Grenze eine Spur einer `Timeline` liest, selbst oder in einem Operator ([[LINE-09]]):

```fuga finding=E-QUELLE-01@2
(Timeline stueck (Track wind (Key 0:00 1.0)))
(Control hell :default 0.5 :range [(track stueck.wind (seconds 0.0)) 5.0])
```

```fuga finding=E-QUELLE-01@3
(Timeline stueck (Track wind (Key 0:00 1.0)))
(defop unten [] -> Float (track stueck.wind (seconds 0.0)))
(Control hell :default 0.5 :range [(unten) 5.0])
```

Was sonst in der `Timeline` falsch ist, stört nicht; an der Spur selbst rechnet der Prüfer nichts:

```fuga finding=E-NAME-02@4,E-QUELLE-01@5
(Timeline stueck
  (Track wind (Key 0:00 1.0))
  (Track licht (Key 0:00 9.0))
  (Track licht (Key 0:00 8.0)))
(Control hell :default 0.5 :range [(track stueck.wind (seconds 0.0)) 5.0])
```

```fuga finding=E-TIMELINE-01@3
(Timeline stueck
  (Track wind (Key 0:01 1.0)
              (Key 0:00 2.0)))
(Control hell :default 0.5 :range [(track stueck.wind (seconds 0.0)) 5.0])
```

```fuga finding=E-FREI-01@1
(Timeline stueck (Track wind (Key 0:00 (control hell))))
(Control hell :default 0.5 :range [(track stueck.wind (seconds 0.0)) 5.0])
```

Ebenso wenig stört ein `defop`, dessen Name schon einen Record, einen Fall oder eine Methode nennt ([[DEFOP-12]]):

```fuga finding=E-NAME-04@2,E-QUELLE-01@3
(defrecord C (x Int))
(defop C [(x Float)] -> Float x)
(Control hell :default (+ 1 0) :range [2 3])
```

```fuga finding=E-NAME-04@2,E-QUELLE-01@3
(defenum E (C))
(defop C [] -> Int 1)
(Control hell :default (+ 1 0) :range [2 3])
```

Nennt der Name eines Interfaces noch etwas anderes, sagt der Prüfer nicht, welcher Typ eine Instanz hat ([[FIND-12]]), und rechnet nicht, was danach fragt; sonst rechnet er:

```fuga finding=E-NAME-02@2
(defenum Mehr)
(definterface Mehr [t] (mehr [(x t)] -> Int))
(defop groesser [(x a)] -> Int :where [(Mehr a)] (mehr x))
(Control hell :default (groesser 1) :range [0 1])
```

```fuga finding=E-NAME-02@2,E-QUELLE-01@4
(defenum Mehr)
(definterface Mehr [t] (mehr [(x t)] -> Int))
(defop groesser [(x a)] -> Int :where [(Mehr a)] 7)
(Control hell :default (groesser 1) :range [0 1])
```

Hat der Prüfer in dem, was der `:default`, eine Grenze oder `:slew` rechnet, etwas auszusetzen oder hält er dort an, rechnet er sie nicht:

```fuga open=library
(defop hell [(x Float)] -> Float (no-such-op x))
(Control h :default (hell 1.0) :range [0 1])
```

```fuga open=library
(definterface Mehr [t] (mehr [(x t)] -> Int))
(instance Mehr Int (mehr [x] (no-such-op x)))
(Control hell :default 1 :range [0 (mehr 1)])
```

```fuga finding=E-TYP-09@1
(defop hell [(x Float)] -> Float (+ x true))
(Control h :default (hell 1.0) :range [0 1])
```

```fuga open=library
(definterface Mehr [t] (mehr [(x t)] -> Int))
(definterface Viel [t] (viel [(x t)] -> Int))
(instance Mehr Int (mehr [x] (no-such-op x)))
(instance Viel Int (viel [x] (mehr x)))
(Control hell :default (viel 1) :range [0 1])
```

Was er in einem anderen Operator oder in einer Instanz findet, deren Methode dort niemand aufruft, ändert daran nichts, auch nicht in derselben Zeile; ebenso wenig ein Hinweis:

```fuga finding=E-QUELLE-01@2 open=library
(defop dunkel [(x Float)] -> Float (no-such-op x)) (defop hell [(x Float)] -> Float (+ x 1))
(Control h :default (hell 1.0) :range [0 1])
```

```fuga finding=E-QUELLE-01@3 open=library
(definterface Mehr [t] (mehr [(x t)] -> Int))
(instance Mehr Int (mehr [x] (no-such-op x)))
(Control hell :default (* 2.0 0.75) :range [0 1])
```

```fuga finding=E-QUELLE-01@1,W-HINWEIS-01@1
(Control h :default (count (for-each [x [1 2] :key 1] x)) :range [0 1])
```

Ebenso, wo die Instanz, die ein Aufruf nimmt ([[IFACE-11]]), nicht jede Methode hat, nicht als Instanz geschrieben ist oder ihr Interface nicht nennt ([[FIND-15]]):

```fuga finding=E-TYP-16@2
(definterface Mehr [t] (mehr [(x t)] -> Int))
(instance Mehr Int (weniger [x] 5))
(Control hell :default 1 :range [0 (mehr 1)])
```

```fuga finding=E-FORM-03@2
(definterface Mehr [t] (mehr [(x t)] -> Int))
(instance Mehr Int _)
(Control hell :default 1 :range [0 (mehr 1)])
```

```fuga finding=E-FORM-03@3
(definterface Mehr [t] (mehr [(x t)] -> Int))
(definterface Viel [t] (viel [(x t)] -> Int))
(instance Int (mehr [x] 1))
(instance Viel Int (viel [x] (mehr x)))
(Control hell :default (viel 1) :range [0 1])
```

Ebenso, wo sie so für den Wert auf der GPU geschrieben ist:

```fuga finding=E-FORM-03@2
(definterface Mehr [t] (mehr [(x t)] -> Int))
(instance (GpuValue Int) (mehr [x] 5))
(Control hell :default 1 :range [0 (mehr 1)])
```

Ebenso, wo kein Typ sagt, welche Instanz gemeint ist, weil das Interface nicht so geschrieben ist:

```fuga finding=E-FORM-03@1
(definterface Mehr [x] (mehr [(x t)] -> Int))
(instance Mehr Int (mehr [x] 5))
(Control hell :default 1 :range [0 (mehr 1)])
```

```fuga finding=E-FORM-03@1,E-TYP-03@1
(definterface Mehr [t] (mehr [(x _)] -> Int))
(instance Mehr Int (mehr [x] 5))
(Control hell :default 1 :range [0 (mehr 1)])
```

Eine kaputte Instanz, die dort niemand nimmt, ändert nichts:

```fuga finding=E-FORM-03@3,E-QUELLE-01@4
(definterface Mehr [t] (mehr [(x t)] -> Int))
(instance Mehr Int (mehr [x] 5))
(instance Mehr Bool _)
(Control hell :default (mehr 1) :range [0 1])
```

Ebenso ein eigenes Rechenzeichen ([[84-own-signs]]), dessen Parameter nicht als solche geschrieben sind: Was `+` mit zwei `Lampe` ergibt, weiß niemand, mit zwei Zahlen wohl:

```fuga finding=E-FORM-03@2
(defrecord Lampe (watt Float))
(defop + [_ (b Lampe)] -> Lampe b)
(defop anteil [(a Lampe)] -> Float (/ a.watt 100.0))
(Control hell :default (anteil (+ (Lampe :watt 60.0) (Lampe :watt 75.0))) :range [0 1])
```

```fuga finding=E-FORM-03@2,E-QUELLE-01@3
(defrecord Lampe (watt Float))
(defop + [_ (b Lampe)] -> Lampe b)
(Control hell :default (+ 1 2) :range [0 1])
```

Welche Instanz das ist, sagt der Typ, den die Zahl im Control hat ([[SRC-10]]): Neben einem `:default` mit Punkt ist auch die Grenze ein `Float`:

```fuga finding=E-QUELLE-01@3
(definterface Mehr [t] (mehr [(x t)] -> t))
(instance Mehr Float (mehr [x] x))
(Control hell :default 1.5 :range [0 (mehr 1)])
```

```fuga finding=E-FORM-03@2,E-QUELLE-01@4
(definterface Mehr [t] (mehr [(x t)] -> t))
(instance Mehr Int _)
(instance Mehr Float (mehr [x] x))
(Control hell :default 1.5 :range [0 (mehr 1)])
```

```fuga finding=E-FORM-03@3
(definterface Mehr [t] (mehr [(x t)] -> t))
(instance Mehr Int (mehr [x] x))
(instance Mehr Float _)
(Control hell :default 1.5 :range [0 (mehr 1)])
```

```fuga finding=E-TYP-09@3
(definterface Mehr [t] (mehr [(x t)] -> t))
(instance Mehr Int (mehr [x] x))
(instance Mehr Float (mehr [x] (+ x true)))
(Control hell :default 1.5 :range [0 (mehr 1)])
```

```fuga open=library
(definterface Mehr [t] (mehr [(x t)] -> t))
(instance Mehr Int (mehr [x] x))
(instance Mehr Float (mehr [x] (no-such-op x)))
(Control hell :default 1.5 :range [0 (mehr 1)])
```

Steht eine Instanz für den Typ richtig da, zählt sie, was auch daneben steht:

```fuga finding=E-TYP-14@3,E-QUELLE-01@4
(definterface Mehr [t] (mehr [(x t)] -> Int))
(instance Mehr Int (mehr [x] 5))
(instance Mehr Int (mehr [x] 1))
(Control hell :default (mehr 1) :range [0 1])
```

```fuga finding=E-FORM-03@3,E-QUELLE-01@4
(definterface Mehr [t] (mehr [(x t)] -> Int))
(instance Mehr Int (mehr [x] 5))
(instance Mehr Int _)
(Control hell :default (mehr 1) :range [0 1])
```

```fuga finding=E-FORM-03@3,E-QUELLE-01@5
(definterface Mehr [t] (mehr [(x t)] -> Int))
(instance Mehr Int (mehr [x] 5))
(instance Mehr (mehr [x] 5))
(defop groesser [(x a)] -> Int :where [(Mehr a)] (mehr x))
(Control hell :default (groesser 1) :range [0 1])
```

Ein Record kann über eine Liste wieder sich selbst halten:

```fuga finding=E-FORM-03@2
(defrecord Baum (wert Int) (kinder (List Baum)))
(derive Eq Baum 1)
(defop blatt [(wert Int)] -> Baum (Baum :wert wert :kinder []))
(Control c :default (if (= (blatt 1) (blatt 2)) 1 2) :range [5 6])
```

Was die Bibliothek ihrem Typ gibt, nimmt ihm auch ein falsch geschriebenes `derive` oder `instance` nicht, das keinen oder diesen Typ nennt: `Int` hat `<`, ein Enum `=` und `Float` `Lerp` ohne das Programm:

```fuga finding=E-FORM-03@1,E-QUELLE-01@2
(derive Ord)
(Control c :default (max 1 2) :range [0 1])
```

```fuga finding=E-FORM-03@2,E-QUELLE-01@3
(defenum Stufe (Leise) (Laut))
(derive Eq Stufe 1)
(Control c :default (if (= (Leise) (Laut)) 1 2) :range [0 1])
```

```fuga finding=E-FORM-03@1,E-QUELLE-01@2
(instance Lerp Float _)
(Control c :default (mix 0.0 4.0 0.5) :range [0 1])
```

Eine Instanz für ein `GpuValue` ist selbst der Fehler ([[IFACE-38]]), und was sie rechnete, weiß niemand:

```fuga finding=E-TYP-16@2 open=island-rasters
(definterface Hell [t] (hell [(x t)] -> Float))
(instance Hell (GpuValue Float) (hell [x] (* 10.0 x)))
(Control zahl :default (count (list (generate (rel 1.0) (fn [p] (hell p.uv.x))))) :range [5 6])
```

```fuga finding=E-TYP-16@2
(definterface Hell [t] (hell [(x t)] -> Float))
(instance Hell (GpuValue Float) (hell [x] 5.0))
(Control zahl :default (hell 6.0) :range [0 1])
```

Steht die für `Float` daneben, rechnet die:

```fuga finding=E-TYP-16@3,E-QUELLE-01@4
(definterface Hell [t] (hell [(x t)] -> Float))
(instance Hell Float (hell [x] x))
(instance Hell (GpuValue Float) (hell [x] (* 10.0 x)))
(Control zahl :default (hell 6.0) :range [0 1])
```

Ist ein `derive` nicht als solches geschrieben, weiß niemand, ob das Enum `<` hat, auch in einem anderen Enum:

```fuga finding=E-FORM-03@2
(defenum Stufe (Leise) (Laut))
(derive Ord Stufe 1)
(Control c :default (if (< (Leise) (Laut)) 2 1) :range [0 1])
```

```fuga finding=E-FORM-03@3
(defenum Stufe (Leise) (Laut))
(defenum Wert (Von Stufe))
(derive Ord Stufe 1)
(derive Ord Wert)
(Control c :default (if (< (Von (Leise)) (Von (Laut))) 2 1) :range [0 1])
```

Ebenso `=` an einem Enum oder einer Liste, in denen ein solcher Record steht:

```fuga finding=E-FORM-03@3
(defrecord Punkt (x Int))
(defenum Wert (Von Punkt))
(derive Eq Punkt 1)
(Control c :default (if (= (Von (Punkt :x 1)) (Von (Punkt :x 1))) 2 1) :range [0 1])
```

```fuga finding=E-FORM-03@2
(defrecord Punkt (x Int))
(derive Eq Punkt 1)
(Control c :default (if (= [(Punkt :x 1)] [(Punkt :x 1)]) 2 1) :range [0 1])
```

Ist das `derive` falsch, das es gibt, rechnet der Prüfer auch nicht:

```fuga finding=E-TYP-12@3
(defenum Stufe (Leise) (Laut))
(defenum Wert (Von Stufe))
(derive Ord Wert)
(Control c :default (if (< (Von (Leise)) (Von (Laut))) 2 1) :range [0 1])
```

Wo nichts nach `<` fragt, ändert ein falsches `derive` nichts:

```fuga finding=E-FORM-03@2,E-QUELLE-01@3
(defenum Stufe (Leise) (Laut))
(derive Ord Stufe 1)
(Control c :default (match (Laut) ((Leise) 1) ((Laut) 2)) :range [0 1])
```

Ein `fn`, den niemand braucht, darf offen lassen, welchen Typ sein Parameter hat ([[FN-32]]); gerechnet wird er nicht:

```fuga finding=E-QUELLE-01@1
(Control c :default (let [f (fn [k] (* k 2)) y 5] y) :range [0 1])
```

```fuga finding=E-QUELLE-01@3
(definterface Mehr [t] (mehr [(x t)] -> Int))
(instance Mehr Int (mehr [x] 5))
(Control c :default (let [f (fn [k] (mehr k)) y 5] y) :range [0 1])
```

Auch was er aufruft, zählt dann nicht:

```fuga finding=E-FORM-03@2,E-QUELLE-01@4
(definterface Mehr [t] (mehr [(x t)] -> Int))
(instance Mehr Int _)
(defop mehr-als [(x Int)] -> Int (mehr x))
(Control c :default (let [f (fn [] (mehr-als 1)) y 5] y) :range [0 1])
```

Was `merge` gibt, hat den Typ seiner Argumente ([[73-library]]):

```fuga finding=E-QUELLE-01@2
(defop erst [(k Int) (g (Fn [(Events Int)] Int))] -> Int k)
(Control c :default (erst 7 (fn [es] (count (merge es es)))) :range [0 1])
```

Hält das Modell erst beim Rechnen an, ist das kein Befund ([[FIND-02]]):

```fuga open=depth
(defop f [(n Int)] -> Int
  (if (< n 1) 0
      (|> (f (- n 1))
          (+ 1) (+ 1) (+ 1) (+ 1) (+ 1) (+ 1) (+ 1) (+ 1) (+ 1) (+ 1)
          (+ 1) (+ 1) (+ 1) (+ 1) (+ 1) (+ 1) (+ 1) (+ 1) (+ 1) (+ 1)
          (+ 1) (+ 1) (+ 1) (+ 1) (+ 1) (+ 1) (+ 1) (+ 1) (+ 1) (+ 1))))
(Control c :default (f 999) :range [0 1])
```

Was sonst im Programm steht, meldet der Prüfer trotzdem:

```fuga finding=E-TYP-09@8 open=depth
(defop f [(n Int)] -> Int
  (if (< n 1) 0
      (|> (f (- n 1))
          (+ 1) (+ 1) (+ 1) (+ 1) (+ 1) (+ 1) (+ 1) (+ 1) (+ 1) (+ 1)
          (+ 1) (+ 1) (+ 1) (+ 1) (+ 1) (+ 1) (+ 1) (+ 1) (+ 1) (+ 1)
          (+ 1) (+ 1) (+ 1) (+ 1) (+ 1) (+ 1) (+ 1) (+ 1) (+ 1) (+ 1))))
(Control c :default (f 999) :range [0 1])
(+ 1 true)
```

Hat der `:default` keinen Wert, hier an der Grenze der Tiefe ([[PURE-29]]), liegt er auch nicht außerhalb:

```fuga clean
(defop f [(x Int)] -> Int (f x))
(Control c :default (f 1) :range [0 1])
```

Auf einer Grenze liegt er im Bereich:

```fuga clean value=1.0,1.0,1.0
(Control hell :default 1.0 :range [0 1])
(control hell)
```

Der Befund nennt den `:default` und den Bereich, wie der Prüfer sie rechnet:

```pycon
>>> list(default_outside_range(gather(read('(Control hell :default 1.5 :range [0 1])'))))
[Finding(code='E-QUELLE-01', line=1, text='der :default 1.5 liegt außerhalb von :range [0.0 1.0]')]
```

Hat eine der Zahlen keinen Wert, vergleicht der Prüfer nicht ([[FAIL-02]]), auch nicht, wenn einem `match` darin der Fall fehlt ([[MATCH-06]]):

```fuga finding=W-HINWEIS-30@1 value=_
(Control hell :default (at! [1.5] 1) :range [0 1])
(control hell)
```

```fuga clean unfinished=2
(defenum Ampel (Rot) (Gruen))
(Control hell :default (match (Gruen) ((Rot) 9)) :range [0 5])
```

Führt der `:default` zu einem Namen, der wie ein Loch gilt ([[FIND-12]]), rechnet der Prüfer ihn nicht, auch wenn es der Fall eines Enums ist, dessen Name so gilt:

```fuga finding=E-NAME-02@2
(defrecord P (x Int))
(defrecord P (y Int))
(defop f [(p P)] -> Int p.x)
(Control c :default (f (P :y 1)) :range [0 5])
```

```fuga finding=E-NAME-02@1
(defenum Seq (Klein) (Gross))
(derive Ord Seq)
(Control c :default (if (< (Klein) (Gross)) 1 2) :range [0 5])
```

Ein anderer `:default` in demselben Programm hat seinen Befund:

```fuga finding=E-NAME-02@2,E-QUELLE-01@3
(defrecord P (x Int))
(defrecord P (y Int))
(Control c :default (+ 3 4) :range [0 5])
```

```fuga finding=E-NAME-02@2,E-QUELLE-01@4
(defrecord P (x Int))
(defrecord P (y Int))
(defenum Seite (Links) (Rechts))
(Control c :default (match (Rechts) ((Links) 1) ((Rechts) 7)) :range [0 5])
```

Heißt noch etwas wie das Control, ist das ein Befund am Namen ([[PORT-02]]) und sagt über die Zahl nichts ([[FIND-02]]):

```fuga finding=E-QUELLE-01@1,E-NAME-02@2
(Control hell :default (+ 1.0 0.5) :range [0 1])
(defisland hell :tick 60 :out [(t Float :init 1.0)] (send 0.5 -> t))
```

```fuga finding=E-QUELLE-01@1,E-NAME-02@2
(Control wind :default (+ 1.0 0.5) :range [0 1])
(Timeline wind (Track v (Key 0:00 0.0)))
```

## Modell

```python
@rule('SRC-12')
def default_outside_range(facts):
    for node in facts.notes.get('controls', []):
        default, lo, hi, slew = numbers_of(node, facts) or (None, None, None, None)
        if lo is not None and (default < lo or hi < default):
            yield Finding('E-QUELLE-01', node.line, f'der :default {show_value(default)} liegt außerhalb von '
                                                    f':range [{show_value(lo)} {show_value(hi)}]')
```
