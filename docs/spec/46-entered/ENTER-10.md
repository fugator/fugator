---
type: rule
id: ENTER-10
title: "Das Bit im Körper eines every-when"
status: interpretation
source: "gefolgert aus kern 4.4 Nr. 5 (\"Das Bit ist Zustand des umgebenden Kontexts\"), E14 (\"Zustand im Körper nach E5 (langsame Zellen …)\") und E16 Regel 6 (\"`entered?` ist eine Zelle\"); so steht es nirgends"
implementation: "kein eigener Code. Ein `if` schreibt die Bits seiner Zweige, wenn es läuft (ENTER-04), und im Körper eines `every-when` läuft es nur, wenn der Körper läuft (EVERY-02)"
---
# ENTER-10 Das Bit im Körper eines `every-when`

> Das Bit eines Kontexts im Körper eines `every-when` ist Zustand im Körper.

Eine Auslegung. Liegt zwischen einem `every-when` und `(entered?)` ein Zweig, ist dieser Zweig der Kontext ([[ENTER-02]]). Er liegt in einem langsameren Kontext, ist aber selbst keiner, und [[ENTER-08]] gilt für ihn nicht. Sein Bit hält, ob er bei der vorigen Aktivierung des umgebenden Kontexts aktiv war ([[ENTER-01]]). Ob das der vorige Tick ist oder der vorige Lauf des Körpers, sagt kein Satz.

Der Satz nimmt den vorigen Lauf. Das Bit ist Zustand (kern 4.4 Nr. 5, [[ENTER-04]]) und eine Zelle (E16 Regel 6: "`entered?` ist eine Zelle"). Es gehört zu dem Kontext, in dem das `if` steht, und das `if` steht im Körper. E14 trennt zwei Dinge: `(entered?)` sieht durch das `every-when` hindurch ("`(entered?)` ist durchsichtig"), Zustand im Körper aber ist langsam ("Zustand im Körper nach E5 (langsame Zellen; `prev` auf äußere Namen ist der vorige äußere Tick)", [[EVERY-04]]). Eine Zelle im Körper wechselt nur, wenn der Körper läuft, wie die eines `prev` ohne Namen im Körper. Ein Zweig, der bei jedem Lauf läuft, tritt dann nur beim ersten ein, auch wenn der Körper dazwischen Ticks auslässt.

Die andere Lesart nähme den Kontext, in dem das `every-when` steht, als umgebenden Kontext und den vorigen Tick als dessen vorige Aktivierung. Dann wäre jeder Lauf nach einem ausgelassenen Tick ein Eintritt in jeden Zweig des Körpers, und ein `(reset-when (entered?) …)` in einem solchen Zweig ließe dort keinen Zustand von einem Lauf zum nächsten.

Im Beispiel läuft der Körper im ersten, zweiten und vierten Tick, und der Zweig läuft bei jedem Lauf. Die andere Lesart sähe im vierten Tick einen Eintritt, weil der Zweig im dritten nicht lief, und hielte ihn im fünften: `true,false,false,true,true`.

```fuga clean value=true,false,false,false,false
(let [an (not (prev an true))]
  (every-when an
    (if true (entered?) false)))
```

Läuft der Zweig bei einem Lauf nicht, tritt er beim nächsten, bei dem er läuft, wieder ein, wie in jedem anderen Kontext; hier geben beide Lesarten dasselbe. Der Zweig lässt den Lauf im zweiten Tick aus und tritt im vierten wieder ein:

```fuga clean value=true,false,false,true,true
(let [t (+ (prev t 0) 1)
      an (not (prev an true))]
  (every-when an
    (if (= t 2) false (entered?))))
```
