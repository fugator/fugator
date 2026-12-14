---
type: rule
id: PURE-24
title: "Die Zeile bei Methoden und Rekursion"
status: proposed
decisions:
  - "[[ADR-0042]]"
implementation: "für Rekursion [[PURE-27]] mit den Stellen aus [[PURE-10]]; Methoden kennt das Modell nicht (Kasten `methods` in [[53-purity]])"
---
# PURE-24 Die Zeile bei Methoden und Rekursion

> Für eine Methode steht er in der Instanz (nf-abschluss 4, Durchgespielt: „Fehler an der Instanz“), für Rekursion an der Zelle oder Wirkung, und der Satz nennt den rekursiven Aufruf.

Der vierte Satz der Empfehlung zu P2 ([[ADR-0042]]); „er“ ist der Befund. Innerhalb der Instanz gilt, was die Empfehlung „überall, wo Reinheit verlangt ist“ sagt: die Zeile dessen, was liest, Zustand hat oder wirkt, oder der Aufruf, der dorthin führt ([[PURE-10]]); Beispiele hat [[PURE-22]].

Bei Rekursion steht E-REKURSION-01 hier in Zeile 3 an der Zelle, und der Satz der Meldung nennt den rekursiven Aufruf in Zeile 4. Weil `zaehle` Zustand hat und an zwei Stellen aufgerufen wird, eine davon in einem Zweig, hält das Modell außerdem an (Kasten `instances` in [[52-defop]], [[DEFOP-04]]); ein Beispiel mit Befund und Halt zugleich steht als Python-Sitzung:

```pycon
>>> facts = gather(read('''(defop zaehle [(n Int)] -> Int
...   (if (= n 0)
...       (prev n 0)
...       (+ 1 (zaehle (- n 1)))))
... (zaehle 3)'''))
>>> [(f.code, f.line, f.text) for f in state_in_recursion(facts)]
[('E-REKURSION-01', 3, 'zaehle ist rekursiv über den Aufruf in Zeile 4 und hat Zustand: prev in Zeile 3')]
```
