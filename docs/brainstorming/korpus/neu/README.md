# Korpus, neu geschrieben

Programme in Fuga nach heutigem Regelsatz, geschrieben vom Ziel auf der Bühne her: wo eine Regel etwas sagt, so wie sie es sagt; wo keine etwas sagt, so wie die Szene es braucht. Wo das Modell anhält, zeigt es, was der Spezifikation fehlt. Fortschritt heißt, wie viele dieser Programme das Modell bestimmt (`../../plan-durchsicht-2026-12-15.md` Abschnitt 1.4; Johannes hat den Ordner am 15.12.2026 auf einer Karte gewählt, ebenda Abschnitt 11, Frage 2).

- Der Treiber des Korpus (`model/drivers/korpus.py`) liest den Ordner mit jedem `python model/spec.py check`. Ein Programm hier darf keinen Fehler haben.
- Jede Datei erklärt ein eigenes Modul. Kein Name hier darf ein Modul des alten Korpus nennen, denn der Treiber findet Module unter allen Dateien des Korpus an ihrem Namen.
- Eine Datei, die ein Szenario trägt, heißt nach ihm (`SZ-16-…`); ihre Seite unter `product/` zeigt auf sie. Eine Datei, die ein Programm des alten Korpus neu schreibt, trägt dessen Nummer und sagt in ihrer ersten Zeile über `module`, was sich geändert hat.
- Die alten Dateien eine Ebene höher bleiben, wie sie sind.

Was der alte Korpus am 16.12.2026 zeigte und warum diese Dateien hier liegen: `../../korpus-bestand-2026-12-16.md`.
