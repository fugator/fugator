---
type: rule
id: RAND-10
title: "Der Name der Zelle steht in keiner Aufrufstelle"
status: proposed
decisions:
  - "[[ADR-0168]]"
implementation: "`labels_of` in [[RAND-02]]"
---
# RAND-10 Der Name der Zelle steht in keiner Aufrufstelle

> Der Name, den ein `hold-when` oder ein `try` mit `:hold` seiner Zelle gibt, steht in keiner Aufrufstelle.

Die Antwort auf #687 ([[ADR-0168]]). [[REWRITE-03]] schreibt ein `hold-when` als `let` aus, mit einem Namen, der sonst nirgends steht, und [[FAIL-23]] ebenso ein `try` mit `:hold`. Die Aufrufstelle eines `random` ist der Weg zu ihm über die Namen der Bindungen und die Zweige ([[RAND-02]]), und ihr Text geht in die Zahl ein ([[RAND-04]]). Weil das Programm hier nichts benennt, zählt auf dem Weg nur der Zweig, wie bei einem `if` und bei `_` ([[LET-09]]):

```pycon
>>> site_texts('(hold-when true (random 1) :init 0.0)')
[(1, '/main/then#0')]
>>> site_texts('(let [a (hold-when true (random 1) :init (random 1))] a)')
[(1, '/main/a/then#0'), (1, '/main/a/else#0')]
>>> site_texts('(try 1.0 :hold (random 1))')
[(1, '/main/case:Err#0')]
```

Schreibt man um ein flackerndes Licht ein `hold-when`, damit es stehen bleiben kann, flackert es darum weiter mit denselben Zahlen wie in einem `if` am selben Ort:

```fuga clean value=0.8871726989746094,0.34072548151016235,0.4696804881095886
(if true (random 1) 0.0)
```

```fuga clean value=0.8871726989746094,0.34072548151016235,0.4696804881095886
(hold-when true (random 1) :init 0.0)
```

In der Bedingung steht ein `random` in keinem Zweig und zählt mit denen daneben:

```pycon
>>> site_texts('(+ (random 1) (hold-when (< (random 1) 0.5) (random 1) :init 0.0))')
[(1, '/main#0'), (1, '/main#1'), (1, '/main/then#0')]
```

Ein `hold-when` in einem anderen bringt wie ein `if` in einem anderen nur seinen Zweig dazu:

```pycon
>>> site_texts('(hold-when true (hold-when true (random 1) :init 0.0) :init 0.0)')
[(1, '/main/then/then#0')]
```
