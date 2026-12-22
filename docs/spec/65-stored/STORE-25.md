---
type: rule
id: STORE-25
title: "true oder false hinter :resume"
status: decided
decisions:
  - "[[ADR-0074]]"
diagnostic: "E-FORM-03"
---
# STORE-25 true oder false hinter :resume

> Hinter `:resume` steht `true` oder `false`; `:resume false` gilt wie keine Angabe.

Aus P12 ([[ADR-0074]], Satz N25), wie andere Angaben am Kopf einer Island ([[ISLAND-14]]):

```fuga clean value=0,1,2,0,1,2
(defisland zaehler :tick 60 :resume false
  :out [(n Int :init 0)]
  (let [k (+ (prev k 0) 1)]
    (send k -> n)))
(port zaehler n)
;; === restart 3
```

```fuga finding=E-FORM-03@1
(defisland zaehler :tick 60 :resume 1
  :out [(n Int :init 0)]
  (send 1 -> n))
(port zaehler n)
```

## Modell

```python
def resume_fault(head, facts):
    value = head.get(':resume')
    if value is None or text_of(value) in ('true', 'false'):
        return False
    facts.note('resume-faults', head)
    return True


HEAD_FAULTS.append(resume_fault)


@rule('STORE-25')
def resume_word(facts):
    for head in facts.notes.get('resume-faults', []):
        value = head.get(':resume')
        yield Finding('E-FORM-03', value.line, f':resume {text_of(value)} an der Island {head.name.text}')
```
