---
type: rule
id: MOD-13
title: "Ein Name, den das Modul nicht sieht"
status: decided
diagnostic: E-NAME-07
decisions:
  - "[[ADR-0073]]"
  - "[[ADR-0088]]"
---
# MOD-13 Ein Name, den das Modul nicht sieht

> Einen Namen, den ein anderes Modul des Programms trägt, den dieses Modul aber nicht sieht, meldet der Prüfer mit `E-NAME-07`.

N13 zu F3, Karte 3 ([[ADR-0073]]).

`anzeige` benutzt `takt`, das Wurzelmodul nur `anzeige`; `use` reicht nichts weiter ([[MOD-48]]), und die Island `zaehl` sieht das Wurzelmodul nicht (F4):

```fuga finding=E-NAME-07@3
(module haupt)
(use anzeige)
(port zaehl n)
;; ---
(module takt)
(defisland zaehl :tick 60 :out [(n Int :init 0)] (send 1 -> n))
;; ---
(module anzeige)
(use takt)
(defop stand [] -> Int (port zaehl n))
```

Ein privater Name ([[MOD-26]]):

```fuga finding=E-NAME-07@3
(module haupt)
(use fx)
(helfer 1.0)
;; ---
(module fx :private [helfer])
(defop helfer [(x Float)] -> Float (* x 10.0))
(defop glow [(x Float)] -> Float (* (helfer x) 0.5))
```

Mit `:as` kommt `glow` nur als `f/glow` ([[MOD-19]]):

```fuga finding=E-NAME-07@3
(module haupt)
(use fx :as f)
(glow 1.0)
;; ---
(module fx)
(defop helfer [(x Float)] -> Float (* x 10.0))
(defop glow [(x Float)] -> Float (* (helfer x) 0.5))
```

Ein `use` eines Moduls der Bibliothek ändert daran nichts, denn es bringt ohne `:as` keinen Namen ([[MOD-06]]):

```fuga finding=E-NAME-07@4
(module haupt)
(use fx :as f)
(use ui)
(glow 1.0)
;; ---
(module fx)
(defop glow [(x Float)] -> Float (* x 0.5))
```

Sieht das Modul unter dem Namen etwas Eingebautes, meint der Name das: `sum` ist hier das eingebaute, und `stat` gehört nicht zum Programm ([[MOD-33]]); mit `mitte` dazu wäre es dasselbe ([[MOD-02]]):

```fuga clean value=6
(module haupt)
(sum [1 2 3])
;; ---
(module stat)
(defop sum [(xs (List Int))] -> Int 0)
```

Bindet das Modul den Namen selbst, meint er die Bindung ([[LET-08]]):

```fuga clean value=2.0
(module haupt)
(use fx)
(let [helfer 2.0] helfer)
;; ---
(module fx :private [helfer])
(defop helfer [(x Float)] -> Float (* x 10.0))
(defop glow [(x Float)] -> Float (* (helfer x) 0.5))
```

Ein Typ und ein Fall sind keine Werte; was die Bindung verdeckt, sind Werte. So bleibt `K` hinter `(List` und `A` im Muster der Name, den das Modul nicht sieht, auch neben einem Eingang, der so heißt ([[PORT-20]]):

```fuga finding=E-NAME-07@4
(module haupt)
(use buehne)
(let [K 1]
  (count (list (List K))))
;; ---
(module buehne)
(use kram)
(defop q [] -> Int 1)
;; ---
(module kram)
(defrecord K (x Int))
```

```fuga finding=E-NAME-07@7,E-NAME-07@8
(module haupt)
(use buehne)
(defrecord K (x Int))
(port welt n)
;; ---
(module buehne)
(defisland welt :tick 60 :in [(K Int :init 0) (l (List K) :init [])] :out [(n Int :init 0)]
  (send (count (list (List K))) -> n))
```

```fuga finding=E-MUSTER-02@8,E-NAME-07@8
(module haupt)
(use buehne)
(defenum E (A) (B Int))
(port welt n)
;; ---
(module buehne)
(defisland welt :tick 60 :in [(A Int :init 0)] :out [(n Int :init 0)]
  (send (match (Some 1) ((A) 1) (_ 2)) -> n))
```

Auch in einem Zweig, der wie das Lesen eines `Stored` aussieht, und hinter einem Wort, das eine Bindung verdeckt: Hier ist `control` eine Zahl, und nichts liest ein Control ([[LET-11]]):

```fuga clean value=1
(use m :as x)
(let [h 1] (match 1 (stored h)))
;; ---
(module m)
(defop h [] -> Int 2)
```

```fuga finding=E-MUSTER-04@3
(use m :as x)
(defenum Look (Hell))
(let [h 1.0] (xfade (Hell) (stored h)))
;; ---
(module m)
(defop h [] -> Float 2.0)
```

```fuga finding=E-KAUSAL-01@2,E-TYP-09@2
(use m :as x)
(let [control 1] (let [h (control h)] h))
;; ---
(module m)
(defop h [] -> Int 2)
```

`xfade` ist hier eine Funktion mit zwei Zahlen, und `(control h)` ein Aufruf; ein Ausgang, der `control` heißt, verdeckt in seinem `:init` nichts:

```fuga finding=E-NAME-07@2
(use m :only [q])
(let [xfade (fn [a b] (+ a b))] (xfade 1.0 (control h)))
;; ---
(module m)
(defop q [] -> Int 1)
(Control h :default 1.0)
```

```fuga finding=E-NAME-07@2,E-FREI-01@2
(use m :only [q])
(defisland i :tick 60 :out [(control Float :init (control h))] (send 1.0 -> control))
;; ---
(module m)
(defop q [] -> Int 1)
(Control h :default 1.0)
```

In der Klammer eines Payloads steht hinter seinem Namen ein Typ; `h` ist dort keiner ([[TYPE-09]]) und liest auch kein Control:

```fuga finding=E-TYP-03@2
(use m :as x)
(defenum Regler (Dreh (control h)))
1
;; ---
(module m)
(Control h :default 1.0)
```

Eine Deklaration ohne Namen macht nichts zu einem; die `1` hinter `Save` hat nur den Befund von [[STORE-13]]:

```fuga finding=E-SPEICHER-02@6 open=library
(use m)
(P 1)
(+ 1 1)
;; ---
(module m)
(defop a [(x Int)] -> Unit (Save 1 x))
```

Ebenso eine Island hinter `:from` ([[MOD-14]]):

```fuga finding=E-NAME-07@3
(module haupt)
(use anzeige)
(defisland w :tick 60 :in [(n Int :init 0 :from zaehl)] :out [(y Int :init 0)] (send n -> y))
(port w y)
;; ---
(module takt)
(defisland zaehl :tick 60 :out [(n Int :init 0)] (send 1 -> n))
;; ---
(module anzeige)
(use takt)
(defop stand [] -> Int (port zaehl n))
```

## Modell

Eine Typvariable ist kein Name eines Moduls ([[TYPE-08]]); dass `stat` einen `defop` `t` trägt, den das Wurzelmodul nicht sieht, ändert an ihr nichts:

```fuga clean value=1
(module haupt)
(use mitte)
(defop id [(x t)] -> t x)
(id 1)
;; ---
(module mitte)
(use stat)
(defop m [] -> Int 1)
;; ---
(module stat)
(defop t [] -> Int 2)
```

Ebenso der Typparameter eines Interfaces; `lib` nennt hier einen `defop` und im zweiten Programm eine Methode wie ihn:

```fuga clean value=2
(use lib)
(hell 1)
;; ---
(module lib)
(definterface Hell [t] (hell [(x t)] -> Int))
(instance Hell Int (hell [x] (+ x 1)))
(defop t [(x Float)] -> Float x)
```

```fuga clean value=2
(use lib)
(t 1)
;; ---
(module lib)
(definterface Hell [t] (t [(x t)] -> Int))
(instance Hell Int (t [x] (+ x 1)))
```

Ob ein Name klein geschrieben ist, zählt nach seinem ersten Zeichen ([[TYPE-08]]); `tA` ist eine Typvariable:

```fuga clean value=1
(module haupt)
(use mitte)
(defop id [(x tA)] -> tA x)
(id 1)
;; ---
(module mitte)
(use stat)
(defop m [] -> Int 1)
;; ---
(module stat)
(defop tA [] -> Int 2)
```

```python
@rule('MOD-13')
def not_seen(facts):
    return forced_findings(facts, 'E-NAME-07', False)
```
