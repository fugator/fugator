---
type: rule
id: SWAP-19
title: "Formen, die die Stelle nicht unterscheidet"
status: decided
decisions:
  - "[[ADR-0108]]"
---
# SWAP-19 Formen, die die Stelle nicht unterscheidet

> Formen derselben Art, deren Zustand die Stelle nicht unterscheidet, ordnet der Swap zu wie Instanzen, die nur eine Nummer unterscheidet: erst über die unveränderte Form, Wert-Literale nicht mitgezählt, dann über die Reihenfolge der übrigen.

Aus K1, Antwort A ([[ADR-0108]]); der Satz beantwortet [[NR-60]]. „Wie Instanzen, die nur eine Nummer unterscheidet“ meint [[SWAP-05]]. Formen derselben Art haben denselben Kopf am umgeschriebenen Baum ([[REWRITE-02]]): zwei `let`, die denselben Namen binden, beide mit einer Zelle für ihn oder beide ohne, zwei `if`, auch ein `when`, das für ein `if` steht ([[EFFECT-18]]), zwei `match`, zwei `xfade`, und zwei Formen, deren Zelle keinen eigenen Namen hat, wie `prev` über einem Ausdruck, `every-when`, `every`, `retain`, `xfade` mit `:time` und die Operatoren aus [[83-state-operators]]. Was die Stelle unterscheidet, findet der Swap wie bisher über die Stelle oder den Namen ([[SWAP-08]], [[SWAP-10]], [[SWAP-18]]); der Satz ordnet nur, was danach offen ist.

Zwei `let` binden `x` an derselben Stelle. Ohne ihre Zahlen sehen sie gleich aus, also gilt die Reihenfolge, und das zweite zählt nach dem Swap in Zwanzigerschritten:

```fuga clean value=11,22,33,54
(+ (let [x (+ (prev x 0) 1)] x) (let [x (+ (prev x 0) 10)] x))
;; === swap 3
(+ (let [x (+ (prev x 0) 1)] x) (let [x (+ (prev x 0) 20)] x))
```

Ein `let`, dessen `x` kein `prev` liest, hält für `x` keine Zelle ([[SWAP-12]]) und nimmt keinem den Zustand. Hier stellt der Swap eines davor, und das andere zählt in Zweierschritten weiter:

```fuga clean value=1,2,3,10,12,14
(let [x (+ (prev x 0) 1)] x)
;; === swap 3
(+ (let [x 5] x) (let [x (+ (prev x 0) (* 2 1))] x))
```

Ebenso ein Parameter, den in Fassung B kein `prev` mehr liest. Seine Zelle übernimmt das `let`, das `x` an derselben Stelle bindet:

```fuga clean value=10,20,20,210,400
(defop f [(x Int)] -> Int (+ x (prev x 0)))
(f 10)
;; === swap 3
(defop f [(x Int)] -> Int (let [x (* 20 x)] (+ x (prev x 0))))
(f 10)
```

Halten beide eine Zelle, der Parameter und ein `let`, bleibt jeder seine: Der Körper hat nur einen Parameter `x`, und das `let` findet das `let`:

```fuga clean value=0,21,32,403,504
(defop f [(x Int)] -> Int (+ (prev x 0) (let [x (+ x 1)] (* 10 (prev x 0)))))
(let [t (+ (prev t 0) 1)] (f t))
;; === swap 3
(defop f [(x Int)] -> Int (+ (prev x 0) (let [x (+ x 1)] (* 100 (prev x 0)))))
(let [t (+ (prev t 0) 1)] (f t))
```

Hält in Fassung B statt des Parameters ein zweites `let` eine Zelle `x`, findet der Parameter nichts von seiner Art, und ohne `confirm` lehnt der Swap ab ([[SWAP-12]]); Fassung A rechnet weiter:

```fuga clean value=0,21,32,43,54
(defop f [(x Int)] -> Int (+ (prev x 0) (let [x (+ x 1)] (* 10 (prev x 0)))))
(let [t (+ (prev t 0) 1)] (f t))
;; === swap 3
(defop f [(x Int)] -> Int (+ (let [x (+ x 1)] (* 10 (prev x 0))) (let [x (* 2 x)] (* 100 (prev x 0)))))
(let [t (+ (prev t 0) 1)] (f t))
```

Zwei `if` nebeneinander, jedes mit einem `(entered?)` in seinem Zweig; der Swap stellt sie um. Ohne ihre Zahlen sehen beide gleich aus, `(if (< _ t) …)`; nach der Reihenfolge bekommt das erste in B den Zustand des ersten in A, und das zweite, `(< 0 t)`, den eines Zweigs, der nie lief, und tritt in Tick 4 noch einmal ein:

```fuga clean value=100,1,1,100,1,1001,3
(let [t (+ (prev t 0) 1)]
  (+ (if (< 0 t) (if (entered?) 100 1) 0) (if (< 5 t) (if (entered?) 1000 2) 0)))
;; === swap 3
(let [t (+ (prev t 0) 1)]
  (+ (if (< 5 t) (if (entered?) 1000 2) 0) (if (< 0 t) (if (entered?) 100 1) 0)))
```

Schreibt die neue Fassung die Schwelle als `(> t 5)`, unterscheidet der Text die beiden: Das `if` mit `(< 0 t)` sieht aus wie beide in A und findet das erste davon, seines; das andere ist übrig und findet das zweite. Kein Zweig tritt noch einmal ein:

```fuga clean value=100,1,1,1,1,1001,3
(let [t (+ (prev t 0) 1)]
  (+ (if (< 0 t) (if (entered?) 100 1) 0) (if (< 5 t) (if (entered?) 1000 2) 0)))
;; === swap 3
(let [t (+ (prev t 0) 1)]
  (+ (if (> t 5) (if (entered?) 1000 2) 0) (if (< 0 t) (if (entered?) 100 1) 0)))
```

Ebenso, wenn beide Fassungen sie so schreiben:

```fuga clean value=100,1,1,1,1,1001,3
(let [t (+ (prev t 0) 1)]
  (+ (if (< 0 t) (if (entered?) 100 1) 0) (if (> t 5) (if (entered?) 1000 2) 0)))
;; === swap 3
(let [t (+ (prev t 0) 1)]
  (+ (if (> t 5) (if (entered?) 1000 2) 0) (if (< 0 t) (if (entered?) 100 1) 0)))
```

Drei Ausgaben nebeneinander (FP-03 aus SZ-08): Der Swap ändert eine Zahl, und jedes `if` findet seines, denn die Zahl zählt nicht mit:

```fuga clean value=(),(),(),(),(),() effects=10->links;20->rechts;1->wuerfel,20->links;40->rechts;2->wuerfel,33->links;60->rechts;3->wuerfel,44->links;80->rechts;4->wuerfel,0->links;0->rechts;1->wuerfel,0->links;0->rechts;1->wuerfel
(let [n     (+ (prev n 0) 1)
      zeigt (< 4 n)]
  (send (if zeigt 0 (* 10 n)) -> links)
  (send (if zeigt 0 (* 20 n)) -> rechts)
  (send (if zeigt 1 n) -> wuerfel))
;; === swap 2
(let [n     (+ (prev n 0) 1)
      zeigt (< 4 n)]
  (send (if zeigt 0 (* 11 n)) -> links)
  (send (if zeigt 0 (* 20 n)) -> rechts)
  (send (if zeigt 1 n) -> wuerfel))
```

Stellt der Swap stattdessen die letzte Ausgabe nach vorn (FP-04), findet das `if` an `wuerfel` seines über den Text, die beiden anderen finden ihres über die Reihenfolge; ihr Zustand bleibt, und nur die Folge der Wirkungen ändert sich:

```fuga clean value=(),(),(),(),(),() effects=10->links;20->rechts;1->wuerfel,20->links;40->rechts;2->wuerfel,3->wuerfel;30->links;60->rechts,4->wuerfel;40->links;80->rechts,1->wuerfel;0->links;0->rechts,1->wuerfel;0->links;0->rechts
(let [n     (+ (prev n 0) 1)
      zeigt (< 4 n)]
  (send (if zeigt 0 (* 10 n)) -> links)
  (send (if zeigt 0 (* 20 n)) -> rechts)
  (send (if zeigt 1 n) -> wuerfel))
;; === swap 2
(let [n     (+ (prev n 0) 1)
      zeigt (< 4 n)]
  (send (if zeigt 1 n) -> wuerfel)
  (send (if zeigt 0 (* 10 n)) -> links)
  (send (if zeigt 0 (* 20 n)) -> rechts))
```

Die Zelle des `every-when` in `farbe` hat keinen eigenen Namen und ist nicht der ganze Wert ihrer Bindung, denn `reset-when` steht darum (FP-16 aus SZ-01). Es ist in seiner Bindung das einzige, und nach dem Swap an `hell` zählt `farbe` weiter:

```fuga clean value=106,112,218,232,340,348,156,164
(defop schritte [] -> Int
  (let [n (+ (prev n 0) 1)] n))
(let [t     (+ (prev t 0) 1)
      eins  (= (mod t 2) 1)
      neu   (= t 7)
      farbe (reset-when neu (every-when eins (schritte)))
      hell  (* 6 t)]
  (+ (* 100 farbe) hell))
;; === swap 3
(defop schritte [] -> Int
  (let [n (+ (prev n 0) 1)] n))
(let [t     (+ (prev t 0) 1)
      eins  (= (mod t 2) 1)
      neu   (= t 7)
      farbe (reset-when neu (every-when eins (schritte)))
      hell  (* 8 t)]
  (+ (* 100 farbe) hell))
```

Die Bindung, an der eine Form steht, findet der Swap wie sonst, hier über den Namen `x` ([[SWAP-10]]), obwohl jetzt ein `let` darum steht; das `prev` darin gibt in Tick 4 noch die 6 aus Tick 3:

```fuga finding=W-ZUSTAND-03@2,W-ZUSTAND-03@6 value=0,2,4,6,12,15
(let [t (+ (prev t 0) 1)
      x (+ 0 (prev (* 2 t) 0))]
  x)
;; === swap 3
(let [t (+ (prev t 0) 1)
      y (let [x (+ 0 (prev (* 3 t) 0))] x)]
  y)
```

Hat Fassung B die Bindung nicht, an der die Form steht, findet sie auch keine, die an keiner Bindung steht. Hier heißt `x` nach dem Swap `y`, und dahinter kommt ein `let` mit `n` ohne Bindung dazu; die Zelle von `n` an `x` ist verloren ([[SWAP-12]]), und ohne `confirm` lehnt der Swap ab:

```fuga clean value=1,2,3,4,5,6
(let [x (+ 0 (let [n (+ (prev n 0) 1)] n))]
  x)
;; === swap 3
(let [y (+ 0 (let [n (+ (prev n 0) 1)] n))]
  (+ (* 1000 y) (let [n (+ (prev n 0) 1)] n)))
```

Ein `when` steht für ein `if`; schreibt der Swap es als `if`, tritt der Zweig nicht noch einmal ein:

```fuga clean value=(),(),(),(),() effects=100->p,2->p,3->p,4->p,5->p
(let [t (+ (prev t 0) 1)]
  (when (< 0 t) (send (if (entered?) 100 t) -> p)))
;; === swap 3
(let [t (+ (prev t 0) 1)]
  (if (< 0 t) (send (if (entered?) 100 t) -> p) (send 0 -> q)))
```

Steht daneben ein `if`, zählt das `when` in der Reihenfolge mit. Beide Texte sind nach dem Swap andere, das erste `if` findet das `when`, das zweite das `if`, und kein Zweig tritt noch einmal ein:

```fuga clean value=(),(),(),() effects=100->p;0->q,1->p;0->q,1->p;0->q,1->p;0->q
(let [t (+ (prev t 0) 1)]
  (when (< 0 t) (send (if (entered?) 100 1) -> p))
  (if (< 9 t) (send (if (entered?) 100 2) -> q) (send 0 -> q)))
;; === swap 3
(let [t (+ (prev t 0) 1)]
  (if (< 0 t) (send (if (entered?) 100 1) -> p) (send 0 -> p))
  (if (< t 0) (send (if (entered?) 100 2) -> q) (send 0 -> q)))
```

Ein `if` bleibt ein `if`, ob es der ganze Wert seiner Bindung ist oder nur ein Teil davon, denn seine Zweige nennt die Stelle in beiden Fällen gleich. Das alte findet sich über den Text, obwohl der Swap ein neues davorstellt:

```fuga clean value=100,1,1,1,1,1001,3
(let [t (+ (prev t 0) 1)
      a (if (< 0 t) (if (entered?) 100 1) 0)]
  a)
;; === swap 3
(let [t (+ (prev t 0) 1)
      a (+ (if (> t 5) (if (entered?) 1000 2) 0) (if (< 0 t) (if (entered?) 100 1) 0))]
  a)
```

Ein `every` steht für ein `every-when` mit `pulse-every` ([[REWRITE-02]], [[EVERY-14]]) und findet seinen Zustand ebenso; weil der Swap seinen Körper ändert, läuft der einmal ([[EVERY-16]]), und die Zählung bis zum nächsten Lauf bleibt:

```fuga clean value=1,1,30,30,50,50,50,50,90,90
(let [t (+ (prev t 0) 1)] (+ 0 (every 4 t)))
;; === swap 2
(let [t (+ (prev t 0) 1)] (+ 0 (every 4 (* 10 t))))
```

Ein `prev` auf einen Namen liest dessen Zelle und hat keine eigene ([[PREV-02]]); es zählt nicht mit. Hier stellt der Swap `(prev t 0)` davor und schreibt den Ausdruck des anderen um; dieses findet seine Zelle, in der die 6 steht:

```fuga finding=W-ZUSTAND-03@2,W-ZUSTAND-03@5 value=1,4,7,9,12,15
(let [t (+ (prev t 0) 1)]
  (+ t (prev (* 2 t) 0)))
;; === swap 3
(let [t (+ (prev t 0) 1)]
  (+ (prev t 0) (prev (+ t t) 0)))
```

Ebenso ein `prev` auf ein Feld: Es liest die Zelle des Namens und aus ihr das Feld. Der Swap stellt `(prev p.x 0)` davor, und das andere findet die 6:

```fuga finding=W-ZUSTAND-03@4,W-ZUSTAND-03@9 value=1,4,7,6,16,20
(defrecord Punkt (x Int))
(let [t (+ (prev t 0) 1)
      p (Punkt :x t)]
  (+ p.x (prev (* 2 t) 0)))
;; === swap 3
(defrecord Punkt (x Int))
(let [t (+ (prev t 0) 1)
      p (Punkt :x t)]
  (+ (prev p.x 0) (prev (* 3 t) 0)))
```

Steht in B keine Form dieser Art mehr, ist der Zustand verloren ([[SWAP-12]]), und ohne `confirm` lehnt der Swap ab; Fassung A rechnet weiter:

```fuga finding=W-ZUSTAND-03@2 value=0,2,4,6,8,10
(let [t (+ (prev t 0) 1)]
  (if (< 0 t) (prev (* 2 t) 0) 1))
;; === swap 3
(let [t (+ (prev t 0) 1)]
  (if (< 0 t) (* 2 t) 1))
```

Ebenso, wo die einzige solche Form in B der ganze Wert ihrer Bindung ist: Ihre Zelle nennt der Name `x`, und die aus A hat keinen ([[SWAP-18]]):

```fuga finding=W-ZUSTAND-03@2,W-ZUSTAND-03@6 value=0,2,4,6,8,10
(let [t (+ (prev t 0) 1)
      x (+ 0 (prev (* 2 t) 0))]
  x)
;; === swap 3
(let [t (+ (prev t 0) 1)
      x (prev (* 3 t) 0)]
  x)
```

Der Kopf meint hier, was er im Programm meint. Bindet Fassung B den Namen eines Operators der Bibliothek selbst, ist ihr `rising` eine andere Form, auch an derselben Stelle: Das `rising` der Bibliothek merkte sich seinen letzten Eingang, und dafür hat das eigene keinen Platz. Fassung A rechnet weiter, im vierten Tick noch einmal mit `true`:

```fuga clean value=[false|false],[false|false],[false|false],[true|false],[false|false],[false|false]
(let [t (+ (prev t 0) 1)] [(rising (< 3 t)) false])
;; === swap 3
(defop rising [(c Bool)] -> Bool (let [n (+ (prev n 0) 1)] (< n 3)))
(let [t (+ (prev t 0) 1)] [(rising true) true])
```

Dasselbe gilt für die Form, die der ganze Wert einer Bindung ist ([[SWAP-18]]):

```fuga clean value=[false|false],[false|false],[false|false],[true|false],[false|false],[false|false]
(let [t (+ (prev t 0) 1) r (rising (< 3 t))] [r false])
;; === swap 3
(defop rising [(c Bool)] -> Bool (let [n (+ (prev n 0) 1)] (< n 3)))
(let [t (+ (prev t 0) 1) r (rising true)] [r true])
```

Ebenso, wo ein `xfade` sein `:time` verliert: Der Swap findet das `xfade`, aber die Gewichte, die es mit `:time` hielt ([[FADE-29]]), haben dort keinen Platz:

```fuga clean value=2.0,2.0,1.8125,1.625,1.4375,1.25
(defenum Look (Hell) (Dunkel))
(let [t (+ (prev t 0) 1)
      l (if (< t 3) (Hell) (Dunkel))]
  (+ 1.0 (xfade l :time 0.06666667 ((Hell) 1.0) ((Dunkel) 0.25))))
;; === swap 3
(defenum Look (Hell) (Dunkel))
(let [t (+ (prev t 0) 1)
      l (if (< t 3) (Hell) (Dunkel))]
  (+ 1.0 (xfade l ((Hell) 1.0) ((Dunkel) 0.25))))
```

Der Wert einer Bindung kann auch ein bloßes Wort sein, etwa ein Loch, eine Zahl oder ein Name. Es ist keine Form und findet keine; die Zelle ist verloren, und ohne `confirm` lehnt der Swap ab:

```fuga clean value=[1|1|1],[2|1|1],[3|2|1],[4|3|2] unfinished=6
(let [t (+ (prev t 0) 1)
      h (history t :depth 3)]
  h)
;; === swap 2
(let [t (+ (prev t 0) 1)
      h _]
  h)
```

```fuga clean value=false,true,3,4
(let [t (+ (prev t 0) 1)
      h (changed? t)]
  h)
;; === swap 2 confirm
(let [t (+ (prev t 0) 1)
      h t]
  h)
```

## Modell

```python
BRANCH = '(branch)'                   # the kind of a branch; no form has this head
PARTING = ('if', 'match', 'xfade')    # the forms with branches


def form_kind(s, side):
    """The kind of a form: its head, that of an if also for the when that stands for it, and another where the program binds
    the name at the head; None for a word, and for a prev that reads the cell of a name, as it holds nothing of its own."""
    if not isinstance(s.node, Seq) or s.node.path in named_prevs(side.facts):
        return None
    head = head_of(s.node) or s.node.open
    if head_of(s.node) and bound_here(s.node.items[0], side.facts):
        return 'call', head
    return 'if' if head == 'when' else head


def let_kind(name, node, side):
    """The kind of a let that binds this name: one where no prev reads it (SWAP-12), another where it is a cell."""
    return 'let', name, computed_anew((node.path, name), side)


def kinds(s, side, moved=()):
    """The kinds a spot counts as: a branch; a let, once for each name it binds and no hint names; another form as its own
    kind, unless SWAP-18 names its cell, but the branches of an if, a match and an xfade follow it all the same."""
    out = [BRANCH] if s.role == 'branch' else []
    if head_of(s.node) == 'let':
        return out + [let_kind(n.text, s.node, side) for n in let_parts(s.node)[0]
                      if not is_blank(n) and (s.node.path, n.text) not in moved]
    kind = form_kind(s, side) if (s.node.path, None) not in moved else None
    return out + [kind] if kind and (s.role != 'value' or kind in PARTING) else out


def twins(p):
    """The forms of a pair of bodies that the Stelle does not tell apart, by their spot, and for each form of A the form
    of B that takes over its state. A form is its kind, the branches to it and its binding, as B has it, and its spot; a call
    of an operator that has another name in B counts as one of that (SWAP-43)."""
    old, new = ([((('call', p.hints.called(kind[1], body is p.new) or kind[1]) if kind[0] == 'call' else kind, s.labels, p.bound(s, body)), s)
                 for s in body.spots for kind in kinds(s, body.side, body.moved)] for body in (p.old, p.new))
    alike = {x[0] for forms in (old, new) for x in forms if sum(x[0] == y[0] for y in forms) > 1}
    many = {x[1]: x for x in old + new if x[0] in alike and head_of(x[1].node) in HOLDING}
    return many, mated(p, old, new, lambda x, pairs: home(x[1].around, many, pairs))


def twin(kind, s, p):
    """The spot of B that takes over the state of this form or branch of A; None where none is left for it."""
    x = p.once(twins, lambda: twins(p))[1].get(((kind, s.labels, p.bound(s, p.old)), s))
    return x and x[1]
```
