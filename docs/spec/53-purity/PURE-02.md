---
type: rule
id: PURE-02
title: "Umschreibungen zählen wie das, worauf sie umschreiben"
status: decided
decisions:
  - "[[ADR-0042]]"
implementation: "kein eigener Code: Der Leser schreibt `(prev x s :reset c)` und `hold-when` aus ([[PREV-15]], [[REWRITE-03]]), und jede Regel sieht den Baum, für den sie stehen; `try` kennt das Modell nicht (Kasten `library` in [[20-expressions]])"
---
# PURE-02 Umschreibungen zählen wie das, worauf sie umschreiben

> Umschreibungen zählen wie das, worauf sie umschreiben (`hold-when`, `(prev x s :reset c)`, `(try e :hold start)`).

Der zweite Satz von Z1 ([[ADR-0042]]). Eine Umschreibung hat keine eigene Bedeutung (kern 1.2): `(prev x start :reset c)` steht für `(if c start (prev x start))`, `(hold-when c k)` für ein `let` mit einem `prev`, und `(try e :hold start)` legt nach `ne-abschluss.md` 5.2b eine Zelle an.

Im `fn` legt `(prev x 0 :reset true)` eine Zelle auf seinen Parameter an; der Satz verlangt E-REIN-01 in Zeile 1, wie für `(if true 0 (prev x 0))` ([[FN-02]]). So auch `hold-when`:

```fuga finding=E-REIN-01@1
(let [f (fn [x] (prev x 0 :reset true))]
  (f 1))
```

```fuga finding=E-REIN-01@1
(let [f (fn [x] (hold-when (< 0 x) x :init 0))]
  (f 1))
```

F47 aus der Probe ohne seine Kopfzeilen: `:hold` im Delegate von `fold` ist eine Zelle, und der Satz verlangt E-REIN-01 in Zeile 2 ([[PURE-11]]). So meldet es auch der Prüfer:

```fuga finding=E-REIN-01@2 size=2x1
(let [xs (list 1.0 2.0 3.0)
      s  (fold 0.0 xs (fn [acc x] (+ acc (try (at! xs 5) :hold 0.0))))]
  (output main (fill (rel 1.0) s)))
```
