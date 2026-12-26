---
type: rule
id: RAND-11
title: "Der bloße Name eines Operators zählt wie sein Aufruf"
status: decided
decisions:
  - "[[ADR-0176]]"
implementation: "`sites_in` in [[RAND-02]]"
---
# RAND-11 Der bloße Name eines Operators zählt wie sein Aufruf

> Für die Aufrufstelle zählt der bloße Name eines Operators wie ein Aufruf dieses Operators an seinem Ort.

Satz aus [[ADR-0176]], so wie er bis dahin als Auslegung von Satz N46 ([[ADR-0092]]) mit [[FN-16]] stand: N46 sagt nicht, ob ein bloßer Name unter den Aufrufen derselben Art mitzählt. Der bloße Name steht für den `fn`, der den Operator an diesem Ort aufruft ([[FN-05]], [[FN-16]]). Der ausgeschriebene `fn` enthält den Aufruf, und der zählt unter den Aufrufen derselben Art ([[RAND-02]]); der Name zählt ebenso, damit beide Fassungen dieselben Zahlen geben. Ob der `fn` je aufgerufen wird, spielt keine Rolle, denn die Nummer folgt dem Text:

```pycon
>>> site_texts('(let [f random] (f))')
[(1, '/main/f#0')]
>>> site_texts('(let [f (fn [] (random))] (f))')
[(1, '/main/f#0')]
>>> site_texts('(let [a [(random 1) (float (first! (sort-by [2] random))) (random 3)]] a)')
[(1, '/main/a#0'), (1, '/main/a#1'), (1, '/main/a#2')]
```

Dasselbe bei einem Operator des Programms:

```pycon
>>> w = '(defop w [(y Int)] -> Float (random y))\n'
>>> site_texts(w + '(let [a [(w 1) (float (first! (sort-by [2] w))) (w 3)]] a)')
[(1, '/w#0'), (2, '/main/a#0'), (2, '/main/a#1'), (2, '/main/a#2')]
>>> site_texts(w + '(let [a [(w 1) (float (first! (sort-by [2] (fn [y] (w y))))) (w 3)]] a)')
[(1, '/w#0'), (2, '/main/a#0'), (2, '/main/a#1'), (2, '/main/a#2')]
```

Die Zahl, die der Aufruf gibt, folgt aus diesem Text:

```fuga finding=W-HINWEIS-03@2 value=true
(defop wuerfel [(y Int)] -> Float (random y))
(let [g wuerfel] (= (g 3) (hash-float 0 (hash "/main/g#0/wuerfel#0") 0 0 3)))
```

```fuga finding=W-HINWEIS-03@1 value=true
(let [g random] (= (g 3) (hash-float 0 (hash "/main/g#0") 0 0 3)))
```

Ein Name am Kopf eines Aufrufs zählt einmal, als Aufruf, und ein Name, den ein `let` bindet, zählt nicht:

```pycon
>>> w = '(defop w [(y Int)] -> Float (random y))\n'
>>> site_texts(w + '(let [a (w 1) g 2 b g] (+ a b))')
[(1, '/w#0'), (2, '/main/a#0')]
```
