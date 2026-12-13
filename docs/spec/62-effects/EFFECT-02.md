---
type: rule
id: EFFECT-02
title: "emit"
status: proposed
decisions:
  - "[[ADR-0041]]"
---
# EFFECT-02 `emit`

> `(emit m)` ist `(send m -> system)`.

Bestätigt als Z8 ([[ADR-0041]]). So steht es in NE Abschnitt 9 Punkt 6 (`brainstorming/ne-abschluss.md`, entschieden am 03.12.2026), und ND nimmt es im Nachtrag vom 03.12.2026 auf (`brainstorming/nd-abschluss.md`): "`(emit m)` ist `(send m -> system)`: eine Wirkung nach außen, ein Ereignis und kein Zustand".

Beide Programme tun dasselbe: Sie senden in jedem Tick eine Warnung an `system`. Was `system` annimmt, kennt das Modell nicht, und dort hält es an (Kasten `builtin-targets` in [[62-effects]]):

```fuga clean open=builtin-targets
(emit (Warn "x"))
```

```fuga clean open=builtin-targets
(send (Warn "x") -> system)
```

Rechnet man den Tick ohne den Prüfer, legen beide dieselbe Wirkung ab:

```pycon
>>> run_ticks(read('(emit 1)'), 1)
[((), [('system', 1, 1)])]
>>> run_ticks(read('(send 1 -> system)'), 1)
[((), [('system', 1, 1)])]
```

## Modell

`emit` steht für ein `send` an `system`: Der Prüfer liest `m` wie den Wert eines `send`, und der Tick legt die Wirkung mit dem Ziel `system` ab. Wie `send` ist `emit` ein Name, den eine Bindung verdeckt ([[LET-08]]). Ein `emit` ohne genau ein Argument liest der Prüfer, bestimmt es aber nicht (Kasten `signatures` in [[20-expressions]]). Wo `check` bei einem `emit` einen Hinweis gibt, weiß das Modell nicht; an jedem `emit` hält es deshalb auch dort an (Kasten `emit-hint` in [[62-effects]]).

```python
@scanner('emit')
def scan_emit(node, scope, owner, facts):
    if len(node.items) != 2:
        leave_open(facts, 'signatures', f'emit in Zeile {node.line} hat nicht genau ein Argument')
    for item in node.items[1:]:
        scan(item, scope, owner, facts)
    facts.note('effects', node)
    leave_open(facts, 'emit-hint', f'emit in Zeile {node.line}')
    stop_at_target(node, 'system', facts)


@form('emit')
def eval_emit(node, env, run):
    run.effects.append(('system', evaluate(node.items[1], env, run), node.line))
    return UNIT
```

```fuga clean open=signatures
(emit)
```

Den Wert liest der Prüfer wie jeden anderen Ausdruck an dieser Stelle, hier ein `prev` ohne Namen ([[PREV-05]]):

```fuga finding=W-ZUSTAND-03@1 open=builtin-targets
(emit (prev (+ 1 1) 0))
```
