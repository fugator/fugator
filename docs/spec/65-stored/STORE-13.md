---
type: rule
id: STORE-13
title: "Der Name eines Stored"
status: decided
decisions:
  - "[[ADR-0074]]"
diagnostic: "E-SPEICHER-02"
---
# STORE-13 Der Name eines Stored

> Hinter `stored` und als erstes Argument von `Save` steht der Name eines `Stored`; sonst meldet der Prüfer `E-SPEICHER-02`.

Aus P7 ([[ADR-0074]], Satz N13):

```fuga finding=E-SPEICHER-02@1
(stored m)
```

```fuga finding=E-SPEICHER-02@2
(let [a 1]
  (Save 3 1)
  a)
```

```fuga clean value=0
(Stored m :type Int :else 0)
(stored m)
```

Auch eine Form ist kein Name, richtig oder falsch geschrieben (nach dem Paket [[ADR-0109]]; vorher stürzte das Modell daran ab). In ihr prüft der Prüfer nichts, weil dort kein Ausdruck steht:

```fuga finding=E-SPEICHER-02@3
(Stored n :type Int :else 0)
(let [a 1]
  (Save (if true) a)
  (stored n))
```

Ebenso, wo als erstes Argument von `Save` ein Ausdruck steht, auch einer, der den Namen eines `Stored` gibt:

```fuga finding=E-SPEICHER-02@2
(Stored n :type Int :else 0)
(let [v 1] (Save (if true n n) v) v)
```

Wo ein Modul, das nicht im Programm steht, den Namen bringen kann, meldet der Prüfer nur das `use` ([[MOD-52]]); was kein Name ist, bringt es nicht:

```fuga finding=E-MODUL-01@1
(use fehlt)
(stored m)
```

```fuga finding=E-MODUL-01@1,E-SPEICHER-02@3
(use fehlt)
(let [a 1]
  (Save 3 1)
  a)
```

Trägt ein anderes Modul einen `defop` `h`, den dieses hier nicht sieht, meldet der Prüfer den Namen hinter `Save` wie jeden anderen; das zweite `h` ist das Element ([[MOD-13]]):

```fuga finding=E-SPEICHER-02@2
(use m :as x)
(for-each [h [1 2]] (Save h h))
;; ---
(module m)
(defop h [] -> Int 2)
```

## Modell

```python
@rule('STORE-13')
def stored_named(facts):
    names = facts.notes.get('stored-names', [])
    for node in facts.notes.get('stored-reads', []) + facts.notes.get('saves', []):
        name = node.items[1]
        if text_of(name) not in names and not (is_name(name) and from_outside(node, name.text, facts)):     # else the module may bring it (MOD-52)
            yield Finding('E-SPEICHER-02', node.line, f'{text_of(node)} nennt kein Stored')
```
