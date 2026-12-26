---
type: rule
id: NATIVE-23
title: "Sonst wie ein `defop`"
status: decided
implementation: "`natives_read` in [[89-native]] macht aus ihm den `defop`, dessen Körper der fremde Code ist"
decisions:
  - "[[ADR-0131]]"
---
# NATIVE-23 Sonst wie ein `defop`

> Für Name, Parameter, Platz und Aufruf eines `defnative` gilt, was für `defop` gilt.

Satz N23 zu P8 ([[ADR-0131]]).

**Der Name** gilt im ganzen Programm, auch vor der Definition ([[DEFOP-07]]); zweimal vergeben ist er ein Fehler ([[DEFOP-11]]), und der Name einer Kernform auch ([[LET-10]]):

```fuga finding=E-NAME-02@4 open=native-code
(defnative f [(x Float)] -> Float
  :crate "a" :symbol "f")
(f 1.0)
(defop f [(x Float)] -> Float x)
```

```fuga finding=E-NAME-04@1 open=native-code
(defnative let [(x Float)] -> Float
  :crate "a" :symbol "f")
1
```

`defnative` selbst ist keine Kernform ([[LET-10]]); eine Bindung darf so heißen und verdeckt es ([[LET-08]]), auch als Teil eines Paars ([[DATA-04]]):

```fuga clean value=3
(let [defnative (fn [x] (+ x 1))]
  (defnative 2))
```

```fuga finding=E-TYP-09@2
(let [[defnative n] (pair 1 2)]
  (defnative n))
```

Auch ein Feld darf so heißen:

```fuga clean value=1
(defrecord Teil (defnative Int))
(let [t (Teil :defnative 1)] t.defnative)
```

Ebenso der Ausgang einer Island und was ein `for-each` bindet; dort ist die Klammer kein `defnative`, sondern ein Eintrag oder ein Aufruf:

```fuga clean value=0,1,1
(defisland i :tick 60 :out [(defnative Int :init 0)] (send 1 -> defnative))
(port i defnative)
```

```fuga finding=E-TYP-09@1
(for-each [defnative [1 2]] (defnative 1))
```

Eine Methode heißt nicht so, denn ihr Name beginnt mit `def` ([[IFACE-10]]):

```fuga finding=E-NAME-04@1
(definterface I [t] (defnative [(x t)] -> Int))
1
```

**Die Parameter** sind positionell oder benannt, mit Vorgabewert oder ohne ([[DEFOP-22]] bis [[DEFOP-27]]):

```fuga clean open=native-code
(defnative f [(x Float) :gain (gain Float :default 1.0)] -> Float
  :crate "a" :symbol "f")
(+ (f 1.0) (f 1.0 :gain 0.5))
```

```fuga finding=E-NAME-02@1 open=native-code
(defnative f [(x Float) (x Int)] -> Float
  :crate "a" :symbol "f")
1
```

**Der Platz** ist die oberste Ebene ([[DEFOP-06]]):

```fuga finding=E-FORM-04@2
(let [a 1]
  (defnative f [(x Float)] -> Float :crate "a" :symbol "f"))
```

Auch dort, wo ein Muster fälschlich `fn` heißt ([[LET-10]]), ist es ein `defnative`:

```fuga finding=E-NAME-04@2,E-FORM-04@2 open=rates
(match 1
  (fn [now (defnative f [(x Float)] -> Float :crate "a" :symbol "f")]))
```

Er gehört nicht zu den Ausdrücken von `main` ([[TICK-03]]), und ein anderes Modul bringt ihn mit `use` ins Programm ([[MOD-01]]):

```fuga clean open=native-code
(use klang)
(fft-real 1.0)
;; ---
(module klang)
(defnative fft-real [(x Float)] -> Float
  :crate "fugator-dsp" :symbol "fft_real")
```

**Der Aufruf** bekommt seine Typen von der Signatur ([[TYPE-05]]):

```fuga finding=E-TYP-09@3 open=native-code
(defnative f [(x Float)] -> Float
  :crate "a" :symbol "f")
(f true)
```

```fuga finding=E-AUFRUF-01@3 open=native-code
(defnative f [(x Float)] -> Float
  :crate "a" :symbol "f")
(f 1.0 2.0)
```

```fuga finding=E-TYP-09@3 open=native-code
(defnative f [(x Float)] -> Float
  :crate "a" :symbol "f")
(not (f 1.0))
```

Sein bloßer Name ist ein Funktionswert ([[FN-05]]), und ein benannter Operator passt dort, wo er rein ist ([[FN-31]]):

```fuga clean open=native-code
(defnative f [(x Float)] -> Float
  :crate "a" :symbol "f")
(defop zweimal [(g (Fn [Float] Float)) (x Float)] -> Float (g (g x)))
(zweimal f 1.0)
```

```fuga finding=E-REIN-01@4 open=native-code
(defnative f [(x Float)] -> Float
  :crate "a" :symbol "f" :state :opaque)
(defop zweimal [(g (Fn [Float] Float)) (x Float)] -> Float (g (g x)))
(zweimal f 1.0)
```
