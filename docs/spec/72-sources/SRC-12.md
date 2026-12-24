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

## Modell

```python
@rule('SRC-12')
def default_outside_range(facts):
    for node in facts.notes.get('controls', []):
        default, lo, hi, slew = numbers_of(node, facts) or (None, None, None, None)
        if lo is not None and not lo <= default <= hi:
            yield Finding('E-QUELLE-01', node.line, f'der :default {show_value(default)} liegt außerhalb von '
                                                    f':range [{show_value(lo)} {show_value(hi)}]')
```
