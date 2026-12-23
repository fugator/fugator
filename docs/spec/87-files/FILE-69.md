---
type: rule
id: FILE-69
title: "`ok?` an einer Quelle"
status: decided
decisions:
  - "[[ADR-0133]]"
implementation: "`new_content` in [[72-sources]] und `ok?` in [[86-devices]]"
---
# FILE-69 `ok?` an einer Quelle

> `(ok? q)` ist an einer Quelle aus einer Datei wahr, solange die Datei da ist und sich ihr Inhalt lesen ließ.

Satz N69 zu P14 ([[ADR-0133]]). Zu P14.

```fuga clean value=false,false,false,true,false,true,false
(File a :file "a.json" :type Int :else 1 :watch true)
(ok? a)
;; @ 4 a 2
;; @ 6 a :gone
;; @ 8 a 2
;; @ 10 a :unreadable
```

```fuga clean value=true,true,false
(Video film :file "wal.mp4" :watch true)
(ok? film)
;; @ 0 film (Video :fps 25 :duration 4.0 :size 2 1)
;; @ 2 film :gone
```

```fuga clean value=false
(File a :file "a.json" :type Int :else 1 :watch true)
(ok? a)
;; @ 0 a :unreadable
```
