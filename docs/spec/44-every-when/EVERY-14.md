---
type: rule
id: EVERY-14
title: "pulse-every zählt die Aktivierungen"
status: decided
decisions:
  - "[[ADR-0070]]"
---
# EVERY-14 `pulse-every` zählt die Aktivierungen

> `(pulse-every n)` zählt die Aktivierungen seines Kontexts und ist wahr, wenn ihre Zahl weniger 1 durch n teilbar ist.

Die Antwort 1 auf [[NR-52]] ([[ADR-0070]], Karte 5). Wahr ist es bei der ersten Aktivierung, der (n+1)-ten, der (2n+1)-ten. Weil es zählt, hat `pulse-every` Zustand, und `(every n k)` teilt die Läufe des Kontexts, in dem es steht ([[44-every-when]]). Allein auf oberster Ebene zählt es die Ticks:

```fuga clean value=true,false,false,true,false,false
(pulse-every 3)
```

Mit n gleich 1 ist es in jeder Aktivierung wahr:

```fuga clean value=true,true
(pulse-every 1)
```

In einem Zweig, der pausiert, zählt es nicht weiter (kern 7 Nr. 10). Im zweiten Tick läuft der Zweig nicht; im dritten ist es die zweite Aktivierung:

```fuga clean value=true,false,false,true
(let [t (+ (prev t 0) 1)]
  (if (= t 2) false (pulse-every 2)))
```

Im Körper eines `every-when` teilt `(every 2 …)` dessen Läufe. Der äußere Körper läuft in den Ticks 1, 2, 4, 6 und 8, der innere bei der ersten, dritten und fünften dieser Aktivierungen:

```fuga clean value=1,1,1,4,4,4,4,8
(let [t (+ (prev t 0) 1)]
  (every-when (= (mod t 2) 0) (every 2 t)))
```

Ein Cue lässt die Zählung von vorn beginnen ([[RESET-02]]). Im vierten Tick läuft der Körper, weil die Aktivierung die erste ist; danach fällt der Schlag im sechsten. `check` zeigt darauf mit dem Hinweis aus [[RESET-05]]:

```fuga finding=W-HINWEIS-13@2 value=1,1,3,4,4,6
(let [t (+ (prev t 0) 1)]
  (reset-when (= t 4) (every 2 t)))
```

Weil `pulse-every` Zustand hat, steht es in keinem `fn` ([[FN-02]]):

```fuga finding=E-REIN-01@1
(let [f (fn [] (pulse-every 2))]
  (f))
```

Im Körper eines `for-each` zählt es je Element ([[EACH-12]]):

```fuga clean value=[true|true],[false|false],[true|true]
(for-each [x [1 2] :key x] (pulse-every 2))
```

Hinter `:key` steht es nicht ([[COLL-58]]):

```fuga finding=E-REIN-01@1
(for-each [x [1 2] :key (if (pulse-every 2) x x)] (prev x 0))
```

`n` nimmt es und sonst nur `:phase` ([[EVERY-23]]):

```fuga finding=E-AUFRUF-01@1
(pulse-every)
```

```fuga finding=E-AUFRUF-01@1
(pulse-every 2 3)
```

```fuga clean value=false,true,false,true
(pulse-every 2 :phase 1)
```

Was in einem Aufruf mit falschen Angaben steht, prüft der Prüfer trotzdem ([[FIND-16]]):

```fuga finding=E-AUFRUF-01@1,E-TYP-09@1
(pulse-every (+ true 1) 2)
```

## Modell

Die Zahl liegt in einer Zelle am Ort der Form; jede Aktivierung, in der die Form rechnet, zählt eins dazu. Ein Reset leert die Zelle mit allem anderen im Körper ([[RESET-02]]). Wo `n` keine ganze Zahl im Text ist, mindestens 1, meldet der Prüfer `E-FORM-03` ([[EVERY-21]]). Den Typ gibt [[54-types]]; den Zustand sehen die Regeln über `fn`, Startwert und Operator ([[40-state]]).

```python
def counted(n, least=1):
    """An Int in the text, at least 1 for the n with which the model computes (EVERY-21), at least 0 for a :phase (EVERY-24)."""
    return is_number(n) and '.' not in n.text and integer(n.text) >= least


def phased(node):
    """(pulse-every n :phase k)."""
    return len(node.items) == 4 and is_keyword(node.items[2]) and node.items[2].text == ':phase'


IN_TEXT |= {'every': {1: 'Int'}, 'pulse-every': {1: 'Int', ':phase': 'Int'}}


@scanner('pulse-every')
def scan_pulse_every(node, scope, owner, facts):
    wrong_count = (len(node.items) == 2 or phased(node)) and not (counted(node.items[1]) or is_blank(node.items[1]))
    wrong_phase = phased(node) and not (counted(node.items[3], 0) or is_blank(node.items[3]))
    if wrong_count:
        facts.note('miscounted', node)                   # E-FORM-03 (EVERY-21)
    if wrong_phase:
        facts.note('misphased', node)                    # E-FORM-03 (EVERY-24)
    wrong = wrong_count or wrong_phase                   # like a hole (FIND-12), but a bare name has its state (FN-15)
    if not wrong or any(is_name(e) and ' ' in e.text for e in node.items[1:]):      # a name that the reader wrote for it (73-library)
        facts.note('pulses', node)
    if wrong:
        return apart(node, node.items[1:], scope, owner, facts)
    for item in node.items[1:]:
        scan(item, scope, owner, facts)


CELLS.append(lambda facts: [(n, 'pulse-every zählt die Aktivierungen') for n in facts.notes.get('pulses', [])])


@form('pulse-every')
def eval_pulse_every(node, env, run):
    cell = (node.path, 'pulse')
    count = run.cells.get(cell, 0) + 1
    run.fresh[cell] = count
    phase = integer(node.items[3].text) if phased(node) else 0          # EVERY-23
    return (count - 1 - phase) % integer(node.items[1].text) == 0
```
