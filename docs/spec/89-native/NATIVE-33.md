---
type: rule
id: NATIVE-33
title: "In einer exakten Island nur deterministisch"
status: decided
diagnostic: E-EXAKT-02
decisions:
  - "[[ADR-0131]]"
---
# NATIVE-33 In einer exakten Island nur deterministisch

> In einer `:exact`-Island ist ein Aufruf, der einen mit `defnative` erklärten Operator ohne `:deterministic` erreicht, `E-EXAKT-02`, und der Fehler nennt den Weg.

Satz N33 zu P7 ([[ADR-0131]]), aus `kern.md` 9.4: In einer `:exact`-Island läuft nativer Code „nur, wenn er sich als deterministisch ausweist“. So steht es in F32 der Probe:

```fuga finding=E-EXAKT-02@5 open=native-code
(defnative rausche [(x Float)] -> Float
  :crate "fugator-test" :symbol "rausche" :pure)
(defisland welt :tick 120 :replicate :exact
  :out [(wert Float :init 0.0)]
  (send (rausche 1.0) -> wert))
(port welt wert)
```

Mit der Angabe und in einer Island, die nicht exakt ist, gibt es keinen Befund:

```fuga clean open=native-code
(defnative rausche [(x Float)] -> Float
  :crate "fugator-test" :symbol "rausche" :pure :deterministic)
(defisland welt :tick 120 :replicate :exact
  :out [(wert Float :init 0.0)]
  (send (rausche 1.0) -> wert))
(port welt wert)
```

```fuga clean open=native-code
(defnative rausche [(x Float)] -> Float
  :crate "fugator-test" :symbol "rausche" :pure)
(defisland welt :tick 120
  :out [(wert Float :init 0.0)]
  (send (rausche 1.0) -> wert))
(+ (rausche 1.0) (port welt wert))
```

Durch einen Operator hindurch steht der Befund am Aufruf in der Island, und er nennt den Weg; ebenso am bloßen Namen, der für einen Aufruf steht ([[FN-05]]):

```fuga finding=E-EXAKT-02@6 open=native-code
(defnative rausche [(x Float)] -> Float
  :crate "fugator-test" :symbol "rausche")
(defop laut [(x Float)] -> Float (* 2.0 (rausche x)))
(defisland welt :tick 120 :replicate :exact
  :out [(wert Float :init 0.0)]
  (send (laut 1.0) -> wert))
(port welt wert)
```

```fuga finding=E-EXAKT-02@6 open=native-code
(defnative rausche [(x Float)] -> Float
  :crate "fugator-test" :symbol "rausche")
(defop zweimal [(g (Fn [Float] Float)) (x Float)] -> Float (g (g x)))
(defisland welt :tick 120 :replicate :exact
  :out [(wert Float :init 0.0)]
  (send (zweimal rausche 1.0) -> wert))
(port welt wert)
```

```pycon
>>> wege = gather(read("""(defnative rausche [(x Float)] -> Float :crate "a" :symbol "r")
... (defop laut [(x Float)] -> Float (* 2.0 (rausche x)))
... (defisland welt :tick 120 :replicate :exact :out [(wert Float :init 0.0)]
...   (send (laut 1.0) -> wert))"""))
>>> [f.text for f in not_deterministic(wege)]
['laut, rausche weist sich nicht als deterministisch aus und läuft in der exakten Island welt']
```

Auch die Methode einer Instanz ist ein Weg. Welche ein Aufruf nimmt, sagt der Typ ([[IFACE-11]]), auch durch einen Operator mit Typvariable: `(schwer 1.0)` und `(leicht p)` erreichen `rausche` nicht, `(schwer p)` in Zeile 11 und `(masse p)` in Zeile 12 erreichen es:

```fuga finding=E-EXAKT-02@11,E-EXAKT-02@12 open=native-code
(defnative rausche [(x Float)] -> Float :crate "fugator-test" :symbol "rausche")
(defrecord P (a Float))
(definterface Masse [t] (masse [(x t)] -> Float) (leicht [(x t)] -> Float))
(instance Masse P (masse [p] (rausche p.a)) (leicht [p] p.a))
(instance Masse Float (masse [x] x) (leicht [x] (rausche x)))
(defop schwer [(x a)] -> Float :where [(Masse a)] (masse x))
(defisland welt :tick 120 :replicate :exact
  :out [(wert Float :init 0.0)]
  (let [p (P :a 1.0)
        a (+ (schwer 1.0) (leicht p))
        b (schwer p)
        c (masse p)]
    (send (+ a (+ b c)) -> wert)))
(port welt wert)
```

Ein Operator der Bibliothek, der ein `Lerp` verlangt, rechnet mit der Instanz des Programms, hier `mix` über ein `Paar`, dessen `Lerp` `derive` aus dem von `P` schreibt, auch im Körper von `misch`:

```fuga finding=E-EXAKT-02@10,E-EXAKT-02@11 open=native-code
(defnative rausche [(x Float)] -> Float :crate "fugator-test" :symbol "rausche")
(defrecord P (a Float))
(defrecord Paar (l P) (r P))
(instance Lerp P (lerp [p q w] (P :a (rausche p.a))))
(derive Lerp Paar)
(defop misch [(x a) (y a)] -> a :where [(Lerp a)] (mix x y 0.5))
(defisland welt :tick 120 :replicate :exact
  :out [(wert Float :init 0.0)]
  (let [p (Paar :l (P :a 1.0) :r (P :a 2.0))
        m (mix p p 0.5)
        n (misch p p)
        k (+ (mix 1.0 2.0 0.5) (misch 1.0 2.0))]
    (send (+ k (+ m.l.a n.l.a)) -> wert)))
(port welt wert)
```

```pycon
>>> wege = gather(read("""(defnative rausche [(x Float)] -> Float :crate "a" :symbol "r")
... (definterface Tief [t] (tief [(x t)] -> Float))
... (instance Tief Float (tief [x] (if (< x 1.0) (rausche x) (weiter x))))
... (defop weiter [(x Float)] -> Float (tief (- x 1.0)))
... (defop auf [(g (Fn [Float] Float)) (x Float)] -> Float (g x))
... (defisland welt :tick 120 :replicate :exact :out [(wert Float :init 0.0)]
...   (send (weiter 3.0) -> wert)
...   (auf tief 3.0))"""))
>>> [(f.line, f.text.split(' weist')[0]) for f in not_deterministic(wege)]
[(7, 'weiter, tief, rausche'), (8, 'tief, rausche')]
```

`delay` ist auch dort erlaubt ([[NATIVE-01]]).

## Modell

```python
@rule('NATIVE-33')
def not_deterministic(facts):
    for line, way, island in calls_reaching(lambda options: ':deterministic' not in options, is_exact, facts):
        yield Finding('E-EXAKT-02', line, f'{way} weist sich nicht als deterministisch aus und läuft in der exakten Island {island}')
```
