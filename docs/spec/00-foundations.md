---
type: chapter
title: "Grundlagen"
status: draft
date: 2026-12-04
needs: []
---
# Grundlagen

Was jedes Kapitel braucht: der Befund, das dritte Urteil und die Verzeichnisse, in die sich Regeln und Formen eintragen. Dieses Kapitel enthält keine Regel der Sprache.

## Befund

Ein Befund ist, was der Prüfer zu einem Programm sagt: ein fester Code, die Zeile und ein Satz. Der erste Buchstabe des Codes nennt die Art: `E` Fehler, `W` Warnung oder Hinweis.

```python
from dataclasses import dataclass


@dataclass(frozen=True)
class Finding:
    code: str
    line: int
    text: str


def is_error(finding):
    return finding.code.startswith('E-')


def copies(value, n):
    """A list of n times this value: [-0.0] * 3 is [0.0, 0.0, 0.0] under PyPy 8.0.1."""
    return [value for _ in range(n)]
```

## Das dritte Urteil

Das Modell kennt drei Urteile: Befund, kein Befund und "nicht bestimmt". Das dritte fällt, wo der Text der Spezifikation nichts sagt oder das Modell einen Teil der Sprache noch nicht enthält. Es nennt immer die Frage, an der es hängt. Raten ist dem Modell verboten: Wo eine Regel fehlt, steht im Code `open_question` und im Vault eine Frage (`type: question`) mit derselben Kennung.

```python
class Unspecified(Exception):
    """The specification does not determine what happens here."""

    def __init__(self, question, what):
        super().__init__(f'{question}: {what}')
        self.question = question


def open_question(question, what):
    raise Unspecified(question, what)
```

```pycon
>>> open_question('NR-00', 'nur ein Beispiel')
Traceback (most recent call last):
    ...
Unspecified: NR-00: nur ein Beispiel
```

## Verzeichnisse

Eine statische Regel ist eine Funktion vom gelesenen Programm auf Befunde; sie trägt sich unter der Kennung ihrer Notiz ein. Eine Form trägt ein, wie sie ausgewertet wird und welche Namen sie bindet. So kann jedes Kapitel seine Form ganz beschreiben, ohne dass ein früheres Kapitel sie kennen muss. Eine Zusage trägt ein, worüber sie spricht, und eine Funktion, die an einem einzelnen Fall sagt, ob sie hält; die Treiber unter `model/drivers/` legen ihr die Fälle vor.

```python
RULES = {}        # rule id -> function(facts) yielding findings
FORMS = {}        # head -> function(node, env, run) giving the value
SCANNERS = {}     # head -> function(node, scope, owner, facts) noting names and uses
GUARANTEES = {}   # guarantee id -> (what it speaks about, function giving True or False)


def rule(ident):
    def register(fn):
        RULES[ident] = fn
        return fn
    return register


def form(head):
    def register(fn):
        FORMS[head] = fn
        return fn
    return register


def scanner(head):
    def register(fn):
        SCANNERS[head] = fn
        return fn
    return register


def guarantee(ident, about):
    def register(fn):
        GUARANTEES[ident] = (about, fn)
        return fn
    return register
```

## Was dem Modell fehlt

Vom dritten Urteil gibt es eine zweite Art: Der Text sagt etwas, aber das Modell enthält es noch nicht. Auch sie hat einen Namen und einen Kasten, `[!missing]`.

```python
class NotModelled(Unspecified):
    """The specification may say it; the model does not contain it yet."""


def not_modelled(part, what):
    raise NotModelled(part, what)
```
