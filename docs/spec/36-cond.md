---
type: chapter
title: "Mehrere Fälle"
status: draft
date: 2026-12-23
needs:
  - "[[00-foundations]]"
  - "[[10-reading]]"
  - "[[20-expressions]]"
  - "[[30-names]]"
  - "[[35-if]]"
---
# Mehrere Fälle

`cond` schreibt mehrere Fälle untereinander, wo sonst eine Treppe aus `if` steht: Im letzten Zweig eines `if` steht wieder ein `if`, und so fort. Es gilt der erste Fall, dessen Bedingung wahr ist. Das Kapitel bringt die Regeln des Pakets Mehrere Fälle ([[ADR-0135]]).

```fuga clean value=0.800000011920929,0.0,0.30000001192092896,1.0
(let [b (+ (prev b 0) 1)]
  (cond ((= b 2) 0.0)     ; Show
        ((= b 3) 0.3)     ; Pause
        ((= b 4) 1.0)     ; Notfall
        :else    0.8))    ; sonst
```

„Fall“ heißt hier ein Paar aus Bedingung und Wert, „letzter Fall“ das `:else` mit seinem Wert. Mit den Fällen eines Enums ([[56-records]]) hat das nichts zu tun; über sie geht `match` ([[58-match]]).

## Wie man es schreibt

![[COND-01]]

![[COND-02]]

![[COND-05]]

![[COND-08]]

Der Prüfer liest, was hinter `cond` steht, Teil für Teil: ein Wort wie `:else` mit dem Ausdruck dahinter, alles andere für sich.

```python
KERN_FORMS = [*CORE_FORMS, 'frame', 'try', 'when', 'hold-when', 'every', 'xfade', 'derive', '|>', 'cond']    # the forms of the language: kern 1.1 and 1.2 (LET-11), cond (COND-08), and the steps of a sequence (chapter 91)


def cond_parts(node):
    """What stands behind the head, part by part, each as its items: a word with what stands behind it, anything else alone."""
    items, parts = node.items[1:], []
    while items:
        size = 2 if is_keyword(items[0]) else 1
        parts.append(items[:size])
        items = items[size:]
    return parts


def is_case(part):
    """(condition value); a word such as :else is no condition."""
    first = part[0]
    return isinstance(first, Seq) and first.open == '(' and len(first.items) == 2 and not is_keyword(first.items[0])


def is_last_case(part):
    return len(part) == 2 and part[0].text == ':else'


def expressions_in_cond(node):
    """The expressions in a cond that is not written as it must be (FIND-09): those of each case, and of a bracket that is
    no case what stands in it. There its first name is none, for it may be the head of a call; and a form of the language
    is one expression as a whole, for its condition may be missing."""
    out = []
    for part in cond_parts(node):
        for item in part:
            if isinstance(item, Atom) or not is_case(part) and is_call(item) and item.items[0].text in KERN_FORMS:
                out.append(item)
            else:
                out += item.items[1:] if not is_case(part) and is_call(item) and is_name(item.items[0]) else item.items
    return tuple(e for e in out if not is_keyword(e))


@scanner('cond')
def scan_cond(node, scope, owner, facts):
    parts = cond_parts(node)
    last = next((k for k, part in enumerate(parts) if is_last_case(part)), len(parts))
    wrong = [(part[0].line, f'{text_of(part[0])} ist kein Paar aus Bedingung und Wert') for part in parts[:last] if not is_case(part)]
    wrong += [(part[0].line, f'{text_of(part[0])} steht nach dem letzten Fall') for part in parts[last + 1:]]
    if last == len(parts):
        wrong.append((node.line, 'dem cond fehlt der letzte Fall; er heißt :else wert, ohne Klammern'))
    elif not any(is_case(part) for part in parts[:last]):
        wrong.append((node.line, 'das cond hat keinen Fall vor dem letzten; ein Fall heißt (bedingung wert)'))
    if wrong:
        facts.malformed += wrong
        return apart(node, expressions_in_cond(node), scope, owner, facts)
    facts.note('conds', node)
    for part in parts:
        for e in part[1:] or part[0].items:
            scan(e, scope, owner, facts)
```

## Was es gibt

![[COND-04]]

![[COND-03]]

![[COND-06]]

![[COND-07]]

Der Leser schreibt jedes `cond`, das richtig dasteht und das keine Bindung verdeckt, in seine Treppe um, bevor der Prüfer das Programm liest (`PROGRAMS` in [[10-reading]]). Danach ist es ein `if` wie jedes andere: Stellen, Abläufe, die GPU, der Zufall und der Swap lesen es, wie ihre Kapitel ein `if` lesen. Jedes `if` steht in der Zeile seines Falls, das erste in der des `cond`. Der Kopf der `if` ab dem zweiten Fall ist ein `LaterCase`; daran erkennen das Rechnen, der Prüfer der Typen und die Regeln über `(entered?)`, dass die Fälle nebeneinander liegen ([[COND-03]], [[COND-06]]). Ein falsch geschriebenes `cond` bleibt stehen, und der Prüfer meldet es ([[COND-05]]).

```python
class LaterCase(Atom):
    """The head of an if that stands for a later case of a cond, not for its first: the cond goes on there."""


def staircase(node, conds):
    """The tree with the ifs each cond at one of these places stands for (COND-04)."""
    if isinstance(node, Atom):
        return node
    items = tuple(staircase(item, conds) for item in node.items)
    if node.path not in conds:
        return Seq(node.open, items, node.line, node.path)
    cases, value = items[1:-2], items[-1]
    for case in reversed(cases[1:]):
        value = Seq('(', (LaterCase('if', case.line),) + case.items + (value,), case.line, case.path)
    return Seq('(', (Atom('if', node.line),) + cases[0].items + (value,), node.line, node.path)


def conds_read(text, trees):
    """The program with the ifs each cond stands for."""
    if not any(leaf.text == 'cond' for tree in trees for leaf in atoms(tree)):
        return trees
    conds = {node.path for node in gather(trees).notes.get('conds', [])}
    return written_anew(trees, [staircase(tree, conds) for tree in trees])


PROGRAMS.append(conds_read)


def goes_on(node):
    """Is this the if of a later case, in which its cond goes on?"""
    return is_call(node) and isinstance(node.items[0], LaterCase)


def stairs_of(node):
    """This if and the ifs of the later cases of its cond, from outside in."""
    return [node] + (stairs_of(node.items[3]) if goes_on(node.items[3]) else [])


def values_of(node):
    """What the cases of this if and of the later cases of its cond give, the last one too."""
    steps = stairs_of(node)
    return tuple(step.items[2] for step in steps) + steps[-1].items[3:]


def eval_cond(node, env, run):
    """The value of the first case whose condition is true, else that of the last. Whoever keeps state about branches is
    told of all cases at once, as they lie side by side (COND-03). A condition that does not run now may read the bit of
    the top level in a later tick (ENTER-03)."""
    for note in WAITED:
        note(run)
    branch = next((step.items[2] for step in stairs_of(node) if evaluate(step.items[1], env, run)), values_of(node)[-1])
    head, condition, *_ = node.items
    for note in BRANCHING:
        note(Seq(node.open, (head, condition, *values_of(node)), node.line, node.path), branch, run)
    return evaluate(branch, env, run)


FORMS['if'] = (lambda original: lambda node, env, run: (eval_cond if goes_on(node.items[3]) else original)(node, env, run))(FORMS['if'])
```

## Kleine Programme

Was dieses Kapitel den kleinen Programmen des Treibers beisteuert (`{}` steht für einen Ausdruck). Mit einem Fall ist ein `cond` ein `if`; die beiden anderen Muster haben einen zweiten, dessen Bedingung das Bit der obersten Ebene liest oder dessen Wert neben dem ersten liegt:

```small 4
(cond ({} {}) :else {})
(cond ({} {}) ((entered?) 1) :else {})
(cond (false {}) ({} {}) :else 1)
```
