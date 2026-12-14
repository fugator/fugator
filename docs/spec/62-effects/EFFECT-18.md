---
type: rule
id: EFFECT-18
title: "when"
status: proposed
decisions:
  - "[[ADR-0003]]"
---
# EFFECT-18 `when`

> `(when c k)` ist `(if c k (nothing))`, hat den Typ `Unit` und steht nur, wo Wirkungen stehen dürfen.

Der zweite Satz von K4 ([[ADR-0003]]); den ersten trägt [[IF-01]], die Ergänzung [[LET-05]]. kern 1.2 führt `when` unter den Umschreibungen: "`(if c k (nothing))`, nur für Wirkungen". [[ADR-0041]] baut darauf: Eine Ebene schaltet man nicht mit `when` ab ([[EFFECT-06]]), und `(when neu (for-each [x xs] (send x -> p)))` geht, weil der `for-each` dort den Typ `Unit` hat ([[EFFECT-05]]).

Mit `an` wahr sendet das Programm in jedem Tick 1 an `p`, mit `an` falsch nichts. Ob `main` einen Port `p` hat, den niemand deklariert, ist offen, und dort hält das Modell an (Kasten `main-ports` in [[62-effects]]):

```fuga clean open=main-ports
(let [an true]
  (when an (send 1 -> p)))
```

Rechnet man den Tick ohne den Prüfer, sieht man die Wirkung nur, wenn die Bedingung wahr ist. Der Wert ist in beiden Fällen `()`:

```pycon
>>> run_ticks(read('(let [an true]\n  (when an (send 1 -> p)))'), 1)
[((), [('p', 1, 2)])]
>>> run_ticks(read('(let [an false]\n  (when an (send 1 -> p)))'), 1)
[((), [])]
```

Weil `(when c k)` den Typ `Unit` hat, darf es vor dem letzten Ausdruck eines Körpers stehen ([[LET-12]]). Der Wert ist 2; mit `an` falsch läuft `(nothing)`, und kein Tick hat eine Wirkung:

```fuga clean value=2,2 effects=-,-
(let [an false]
  (when an (nothing))
  2)
```

```fuga clean value=(),()
(when true (nothing))
```

Hat `k` einen anderen Typ als `Unit`, haben die Zweige des `if`, für das `when` steht, verschiedene Typen ([[IF-01]]). Wie an jedem solchen `if` hält das Modell an, ob der Zweig läuft oder nicht (Kasten `signatures` in [[20-expressions]]):

```fuga clean open=signatures
(when true 1)
```

```fuga clean open=signatures
(when false 1)
```

Wo keine Wirkung stehen darf, sagen andere Regeln: im Körper eines `fn` ([[FN-02]]: "sendet nicht"), im Startwert eines `prev` ([[PREV-10]]) und wo Reinheit verlangt ist ([[PURE-06]]). Steht dort ein `when`, verlangt der Satz einen Fehler; welchen Code er hat, fragt [[NR-66]], und dort hält das Modell an.

Weil `when` für ein `if` steht, ist `k` ein Zweig. `(entered?)` in einem eigenen Zweig eines Startwerts ist deshalb auch hier `E-REIN-05` ([[ENTER-09]]), an `(entered?)` in Zeile 2. Das `when` steht im Startwert; der Prüfer meldet den Fehler und hält an [[NR-66]] an; das Beispiel steht deshalb als Python-Sitzung mit der Regel aus [[ENTER-09]]:

```pycon
>>> facts = gather(read('(defop zeige [(b Bool)] -> Unit (nothing))\n(let [x (prev x (do (when true (zeige (entered?))) 1))]\n  x)'))
>>> [(f.code, f.line) for f in own_branch_in_start(facts)]
[('E-REIN-05', 2)]
>>> [q.split(':')[0] for q in facts.undetermined]
['NR-66']
```

## Modell

`when` ist keine der siebzehn Kernformen ([[LET-10]]); wie die anderen Köpfe aus kern 1.2 verdeckt eine Bindung ihn ([[LET-11]]). Sonst rechnet das Modell `(when c k)` wie das `if`, für das es steht: Es rechnet `c`, sagt den Funktionen in `BRANCHING` ([[35-if]]), ob `k` läuft, und rechnet `k` nur dann. Den anderen Zweig, `(nothing)`, schreibt es nicht hin: Er hat den Wert `UNIT`, und was die Umschreibung einsetzt, verdeckt keine Bindung ([[REWRITE-01]]). Wie beim `if` probt es `k`, wenn es nicht läuft ([[IF-01]]); die Probe legt keine Wirkung ab, weil sie mit einem eigenen Tick rechnet. Für [[ENTER-09]] merkt sich der Prüfer die Form und trägt in `BRANCHES` ein, dass `k` dort als Zweig zählt; ein `when`, den eine Bindung verdeckt, ist ein Aufruf und kein Zweig. Ein `when` ohne genau eine Bedingung und einen Zweig liest der Prüfer, bestimmt es aber nicht (Kasten `signatures`).

```python
@scanner('when')
def scan_when(node, scope, owner, facts):
    if len(node.items) != 3:
        leave_open(facts, 'signatures', f'when in Zeile {node.line} ist nicht als (when c k) geschrieben')
    else:
        facts.note('whens', node)
    for item in node.items[1:]:
        scan(item, scope, owner, facts)


@form('when')
def eval_when(node, env, run):
    condition, effect = node.items[1:]
    runs = truth(evaluate(condition, env, run), 'when')
    for note in BRANCHING:
        note(node, effect if runs else None, run)
    if not runs:
        same_kind(node, UNIT, effect, env, run)
        return UNIT
    value = evaluate(effect, env, run)
    if not isinstance(value, Unit):
        not_modelled('signatures', f'die Zweige des when in Zeile {node.line} haben verschiedene Arten')
    return value


def when_branches(node, facts):
    """Is this call a when the scanner read? Its effect is then a branch (ENTER-09)."""
    return any(w is node for w in facts.notes.get('whens', []))


BRANCHES.append(when_branches)


def when_where_no_effect(facts):
    """A when where no effect may stand (no_effect_may_stand in chapter 62) waits for NR-66."""
    for node in facts.notes.get('whens', []):
        if no_effect_may_stand(node, facts):
            leave_open(facts, 'NR-66', f'when in Zeile {node.line} steht, wo keine Wirkung stehen darf')


AFTER.append(when_where_no_effect)
```

```fuga clean open=signatures
(when true)
```

```fuga clean open=signatures
(when true (nothing) (nothing))
```

Die Bedingung liest der Prüfer wie jeden anderen Ausdruck, hier ein `prev` ohne Namen ([[PREV-05]]). Im ersten Tick ist sie wahr, danach falsch; der Wert ist beide Male `()`:

```fuga finding=W-ZUSTAND-03@1 value=(),()
(when (prev (not true) true) (nothing))
```

Weil `k` ein Zweig ist, liest ein `(entered?)` darin das Bit dieses Zweigs ([[ENTER-02]], [[ENTER-04]]): Es ist wahr, wenn `k` läuft und im Tick davor nicht lief. Hier läuft `k` im zweiten und im vierten Tick, und beide Male ist `(entered?)` wahr. Das Modell hält am Ziel `p` an; die Sitzung rechnet ohne den Prüfer:

```pycon
>>> run_ticks(read('(let [t (+ (prev t 0) 1)]\n  (when (= (mod t 2) 0) (send (entered?) -> p))\n  t)'), 4)
[(1, []), (2, [('p', True, 2)]), (3, []), (4, [('p', True, 2)])]
```
