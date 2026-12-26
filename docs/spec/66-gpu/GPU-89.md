---
type: rule
id: GPU-89
title: "append holt einen Pool der GPU nur über readback"
status: proposed
decisions:
  - "[[ADR-0174]]"
diagnostic: E-GPU-19
---
# GPU-89 append holt einen Pool der GPU nur über readback

> Einen Pool auf der GPU ohne `readback` mit `append` an eine Sammlung auf der CPU zu hängen ist ein Fehler, `E-GPU-19`.

Antwort auf einer Karte ([[ADR-0174]]). `append` rechnet auf der CPU, wenn sein Ziel dort liegt, und zurück geht es nur über `readback` ([[GPU-11]]), den der Compiler nie von selbst einfügt ([[GPU-09]]). Der Fehler steht am `append`, und die Meldung nennt den Ausweg ([[GPU-10]]):

```fuga finding=E-GPU-19@2
(let [funken (pool Int :capacity 2 :init (fn [i] 5))]
  (append (pool Int :capacity 4 :domain :cpu) funken))
```

```fuga finding=E-GPU-19@3
(let [funken (pool Int :capacity 2 :init (fn [i] 5))]
  (count
    (append
      [1]
      funken)))
```

Mit `readback` kommen die Werte einen Tick später, wie überall sonst ([[GPU-57]]), und der Hinweis auf die Kosten steht daneben ([[GPU-72]]):

```fuga finding=W-HINWEIS-11@3 value=<_|_|_|_>,<5|5|_|_>
(let [funken (pool Int :capacity 2 :init (fn [i] 5))]
  (append (pool Int :capacity 4 :domain :cpu)
          (readback funken [])))
```

An einer Liste ist es dasselbe, denn sie liegt auf der CPU ([[GPU-06]]):

```fuga finding=W-HINWEIS-11@2 value=[1],[1|5|5]
(let [funken (pool Int :capacity 2 :init (fn [i] 5))]
  (append [1] (readback funken [])))
```

An einer `Seq` auch; dass sie nie ein Ziel ist, steht daneben ([[COLL-65]]):

```fuga finding=E-GPU-19@2,E-SAMMLUNG-08@2
(let [funken (pool Int :capacity 2 :init (fn [i] 5))]
  (append (range 2) funken))
```

Hin zur GPU braucht es nichts ([[GPU-03]]), und zwischen zwei Pools auf derselben Seite auch nicht:

```fuga clean value=gpu<5|5|_|_>
(let [neu (pool Int :capacity 2 :domain :cpu :init (fn [i] 5))]
  (append (pool Int :capacity 4) neu))
```

```fuga clean value=gpu<5|5|_|_>
(let [neu (pool Int :capacity 2 :init (fn [i] 5))]
  (append (pool Int :capacity 4) neu))
```

```fuga clean value=<5|5|_|_>
(let [neu (pool Int :capacity 2 :domain :cpu :init (fn [i] 5))]
  (append (pool Int :capacity 4 :domain :cpu) neu))
```

## Woher der Pool kommt

Es gilt auch, wenn erst ein Name, ein `filter` oder eine Form den Pool weiterreicht. Hier hat das Programm Pools auf beiden Seiten, `g` liegt auf der GPU und `c` auf der CPU, und jeder dieser Wege zeigt, welcher es ist:

```pycon
>>> beide = '(let [g (pool Int :capacity 2)\n      c (pool Int :capacity 2 :domain :cpu)]\n  (append [1] {}))'
>>> wege = ['{0}', '(filter {0} (fn [x] true))', '(append {0} [2])', '(if true {0} {0})', '(let [a 1] {0})', '(do {0})',
...         '(reset-when false {0})', '(every-when true {0})', '(for-each [x {0}] x)', '(prev {0} {0})', '(match 1 (1 {0}) (_ {0}))']
>>> def sagt(name):
...     alle = [gather(read(beide.format(weg.format(name)))) for weg in wege]
...     return [[f.line for f in RULES['GPU-89'](facts)] + facts.undetermined for facts in alle]
>>> sagt('g') == [[3]] * len(wege), sagt('c') == [[]] * len(wege)
(True, True)
```

Kommt der Pool über einen Parameter, steht der Fehler auch dann am `append` und nicht am Aufruf:

```fuga finding=E-GPU-19@2
(let [funken (pool Int :capacity 2 :init (fn [i] 5))
      f (fn [ys] (append [1] ys))]
  (f funken))
```

```fuga finding=E-GPU-19@3
(let [funken (pool Int :capacity 2 :init (fn [i] 5))
      f (fn [x] x)]
  (append (f [1]) funken))
```

Woher ein Pool hinter einer Funktion kommt, verfolgt der Prüfer nicht. Liegen alle Pools des Programms auf einer Seite, liegt auch dieser dort, wie eben. Liegen sie auf beiden, hält das Modell an (Kasten `pool-domains` in [[64-collections]]), aber nur, wo der Fehler daran hängt:

```fuga clean open=pool-domains
(let [auf-gpu (pool Int :capacity 2 :init (fn [i] 5))
      auf-cpu (pool Int :capacity 2 :domain :cpu)
      f (fn [x] x)]
  (append [1] (f auf-gpu)))
```

```fuga clean open=pool-domains
(let [auf-gpu (pool Int :capacity 2 :init (fn [i] 5))
      auf-cpu (pool Int :capacity 2 :domain :cpu)
      f (fn [x] x)]
  (append (f auf-cpu) auf-gpu))
```

```fuga clean value=<5|_>
(let [auf-gpu (pool Int :capacity 2 :init (fn [i] 5))
      auf-cpu (pool Int :capacity 2 :domain :cpu)
      f (fn [x] x)
      neu (fn [x] [x])]
  (append (f auf-cpu) (neu 5)))
```

```fuga clean value=gpu<5|_>
(let [auf-gpu (pool Int :capacity 2)
      auf-cpu (pool Int :capacity 1 :domain :cpu :init (fn [i] 5))
      f (fn [x] x)]
  (append (f auf-gpu) auf-cpu))
```

Ebenso, wo der Text beide Seiten zeigt:

```fuga clean open=pool-domains
(let [auf-gpu (pool Int :capacity 2)
      auf-cpu (pool Int :capacity 2 :domain :cpu)]
  (append [1] (if true auf-cpu auf-gpu)))
```

## Im GPU-Körper

In einem GPU-Körper legt `append` etwas an, und das ist dort schon ein Fehler ([[GPU-29]]); `readback` hülfe da nicht:

```fuga finding=E-GPU-04@3
(let [funken (pool Int :capacity 2 :init (fn [i] 5))]
  (generate (vox 2 1 1) (fn [p]
    (count (append [1] funken)))))
```

Rechnet dieselbe Funktion auch auf der CPU, hat sie beide Fehler, den einen am Aufruf im GPU-Körper und den anderen am `append`:

```fuga finding=E-GPU-19@2,E-GPU-04@4
(let [funken (pool Int :capacity 2 :init (fn [i] 5))
      f (fn [x] (count (append [1] funken)))
      a (f 1)]
  (generate (vox 2 1 1) (fn [p] (f a))))
```

## Neben einem Loch

Wo ein Loch noch sagen kann, auf welcher Seite ein Pool liegt, meldet der Prüfer nichts ([[FIND-17]]):

```fuga clean unfinished=1 value=_
(let [funken (pool Int :capacity 2 :domain _ :init (fn [i] 5))]
  (append [1] funken))
```

```fuga clean unfinished=2 value=_
(let [funken (pool Int :capacity 2 :init (fn [i] 5))
      ziel (pool Int :capacity 4 :domain _)]
  (append ziel funken))
```

```fuga clean unfinished=2 value=_
(let [funken (pool Int :capacity 2 :init (fn [i] 5))]
  (append _ funken))
```

Das gilt auch für ein Loch, dem erst eine andere Stelle den Typ eines Pools gibt, hier das `if`, und für einen Aufruf, dessen Operator noch fehlt:

```fuga clean unfinished=2 value=_
(let [funken (pool Int :capacity 2 :init (fn [i] 5))
      alt _
      beide (if true alt funken)]
  (append [1] alt))
```

```fuga clean unfinished=2 value=_
(let [funken (pool Int :capacity 2 :init (fn [i] 5))
      alt (_ 1)
      beide (if true alt funken)]
  (append [1] alt))
```

Kann ein Loch dem Programm noch einen Pool auf der CPU geben, sind nicht sicher alle auf der GPU:

```fuga clean open=pool-domains unfinished=3
(let [funken (pool Int :capacity 2 :init (fn [i] 5))
      f (fn [x] x)
      andere _]
  (append [1] (f funken)))
```

Und fehlt noch der Operator, der die Funktion bekommt, kann sie ein GPU-Körper werden:

```fuga clean unfinished=2 value=_
(let [funken (pool Int :capacity 2 :init (fn [i] 5))]
  (_ (vox 2 1 1) (fn [p] (count (append [1] funken)))))
```

## Modell

Ob das Ziel oder die Sammlung dahinter ein Pool ist, sagt der Typ. Auf welcher Seite er liegt, sucht der Prüfer dort, woher er kommt; zeigt der Text es nicht, zählen alle Pools des Programms und jedes Loch, das noch einen machen kann.

```python
def pool_sides(node, facts, seen=()):
    """Where the pool that this expression gives may lie, as far as the text shows it: 'cpu', 'gpu', and 'hole' where a hole may still say it."""
    if node.path in seen:
        return set()
    if nobody_knows(node, facts) or not_chosen(node.path, facts):
        return {'hole'}
    head = built_in(node, facts)
    if is_name(node):
        parts = [bound_expression(node, facts)]
    elif head in IN_PARENTHESES or head == 'for-each':
        parts = gives_on(node, facts)
    else:
        parts = {'let': node.items[-1:], 'do': node.items[-1:], 'reset-when': node.items[-1:], 'every-when': node.items[-1:],
                 'if': node.items[2:], 'prev': node.items[1:], 'filter': node.items[1:2], 'append': node.items[1:2]}.get(head, [None])
    if None not in parts:
        return set().union(*(pool_sides(part, facts, (*seen, node.path)) for part in parts))
    side = {'pool': 'cpu', 'gpu-pool': 'gpu', 'either-pool': 'hole'}
    if head == 'pool':
        return {side[kind] for kind in kinds_of(node, facts)}
    return {'cpu', 'gpu'} if facts.notes.get('holes') or facts.notes.get('apart') else {side[kind] for kind in pool_kinds(facts)}


@rule('GPU-89')
def append_to_the_cpu(facts):
    """At the append, wherever it computes on the CPU. The model stops where the finding hangs on a side that the text does not show."""
    for node in facts.notes.get('operations', []):
        if node.items[0].text != 'append' or len(node.items) != 3 or any(inside(node, facts) for inside in IN_GPU_BODY) and not on_top(node, facts):
            continue
        names = [getattr(final_type(part, typing(facts)), 'name', '') for part in node.items[1:]]
        if names not in (['List', 'Pool'], ['Pool', 'Pool']):
            continue
        to, what = [pool_sides(part, facts) if name == 'Pool' else {'cpu'} for part, name in zip(node.items[1:], names)]
        if 'hole' in to | what or 'cpu' not in to or 'gpu' not in what:
            continue
        if len(to) == len(what) == 1:
            yield Finding('E-GPU-19', node.line, 'append holt einen Pool der GPU auf die CPU; dazwischen gehört ein readback, (append xs (readback pool []))')
        else:
            leave_open(facts, 'pool-domains', f'ob das append in Zeile {node.line} einen Pool der GPU auf die CPU holt')
```
