---
type: rule
id: STORE-12
title: "Zwei Stored mit demselben Namen"
status: decided
decisions:
  - "[[ADR-0074]]"
diagnostic: "E-NAME-02"
---
# STORE-12 Zwei Stored mit demselben Namen

> Zwei `Stored` mit demselben Namen meldet der Prüfer mit `E-NAME-02` am zweiten.

Aus P6 ([[ADR-0074]], Satz N12), wie zwei Islands desselben Namens ([[ISLAND-16]]). Ein `Stored` heißt im ganzen Programm gleich, nicht je Modul (Karte F4 im Paket Module):

```fuga finding=E-NAME-02@2
(Stored n :type Int :else 0)
(Stored n :type Float :else 0.0)
(stored n)
```

```fuga clean value=1
(Stored n :type Int :else 0)
(Stored m :type Int :else 1)
(+ (stored n) (stored m))
```

## Modell

```python
@rule('STORE-12')
def stored_twice(facts):
    seen = set()
    for node in facts.notes.get('stored-written', []):
        if stored_name(node) in seen:
            yield Finding('E-NAME-02', node.line, f"Stored '{stored_name(node)}' ist weiter oben schon deklariert")
        seen.add(stored_name(node))
```
