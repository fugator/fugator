---
type: rule
id: ENTER-15
title: "Ein neues (entered?) liest das Bit seines Kontexts"
status: decided
decisions:
  - "[[ADR-0074]]"
implementation: "kein eigener Code: `(entered?)` liest das Bit seines innersten Kontexts ([[ENTER-02]]), und `swap` ([[69-swap]]) gibt einem zugeordneten Kontext sein Bit mit ([[ENTER-13]])"
---
# ENTER-15 Ein neues (entered?) liest das Bit seines Kontexts

> Ein `(entered?)`, das ein Swap in einen zugeordneten Kontext schreibt, liest das Bit dieses Kontexts.

Aus F4, Antwort B ([[ADR-0074]], Satz N52), nach E16 Regel 6 und kern 4.4 Nr. 5. F4: Fassung B schreibt `(entered?)` auf die oberste Ebene von `main`, einen Kontext, den der Swap zuordnet. Es liest dessen Bit und ist nicht wahr. Das Beispiel des Dokuments gibt danach `t`; dann gäbe eine Ablehnung dasselbe, deshalb gibt Fassung B hier das Zehnfache:

```fuga clean value=1,2,3,40,50,60
(let [t (+ (prev t 0) 1)]
  t)
;; === swap 3
(let [t (+ (prev t 0) 1)]
  (if (entered?) 100 (* 10 t)))
```
