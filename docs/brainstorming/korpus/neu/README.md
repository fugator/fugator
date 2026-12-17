# Korpus, neu geschrieben

Programme in Fuga nach heutigem Regelsatz: wo eine Regel etwas sagt, so wie sie es sagt; wo keine etwas sagt, so wie das Programm es braucht. Wo das Modell anhält, zeigt es, was der Spezifikation fehlt. Johannes hat den Ordner am 15.12.2026 auf einer Karte gewählt (`../../plan-durchsicht-2026-12-15.md` Abschnitt 11, Frage 2) und am 16.12.2026 gebeten, den alten Korpus nach heutigem Regelsatz neu zu schreiben, um abzuschätzen, wie weit die Spezifikation ist (`../../korpus-bestand-2026-12-16.md`).

Zwei Arten von Dateien liegen hier:

- Programme von Szenarien, geschrieben vom Ziel auf der Bühne her. Eine solche Datei heißt nach ihrem Szenario (`SZ-01-…` bis `SZ-16-…`), und ihre Seite unter `product/` zeigt auf sie. Fortschritt im Sinn von Plan Abschnitt 1.4 heißt, wie viele dieser Programme das Modell bestimmt. Benutzt ein Szenario das Modul eines anderen, liegt das andere in zwei Dateien, denn nur das Wurzelmodul hat Ausdrücke auf oberster Ebene ([[MOD-25]]): `SZ-nn-…-modul.fuga` mit den Deklarationen und Definitionen und `SZ-nn-….fuga` mit dem Wurzelmodul, das sie zeigt. So liegen SZ-01, SZ-03, SZ-04 und SZ-06, deren Module SZ-07 benutzt. Die Programme, die bis zum 17.12.2026 auf den Seiten standen, tragen ihren Hinweis auf die Seite als Kommentar in der Zeile von `(module …)`, damit ihre Zeilen dieselben bleiben.
- Programme des alten Korpus, neu geschrieben mit den Änderungen, die der heutige Regelsatz verlangt, sonst wie sie waren, mit ihrer Zeile `;; Trifft:`. Eine solche Datei trägt die Nummer des alten Programms und sagt in ihrer ersten Zeile über `module`, was sich geändert hat. Sie zeigen, wie weit der alte Korpus heute kommt, und werden getrennt von den Szenarien gezählt.

Für beide gilt:

- Der Treiber des Korpus (`model/drivers/korpus.py`) liest den Ordner mit jedem `python model/spec.py check`. Ein Programm hier darf keinen Fehler haben.
- Jede Datei erklärt ein eigenes Modul, und kein Modul hier heißt wie eines des alten Korpus, denn der Treiber findet Module unter allen Dateien des Korpus an ihrem Namen. Ein Modul des alten Korpus zu benutzen, das sich nicht ändern muss, ist erlaubt (`abend-welt.fuga` benutzt `abend.controls`).
- Die alten Dateien eine Ebene höher bleiben, wie sie sind.
