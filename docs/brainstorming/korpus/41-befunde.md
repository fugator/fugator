---
status: draft
date: 2026-12-19
---
# Korpus 41: Marionette in PGA und klassisch

Frage: Ist geometrische Algebra für Fugator ein Vorteil? Gemessen an einem Fall aus der Show, der Marionette: fünf Körper, zwei Hüften (Kugelgelenk mit Swing-Kegel), zwei Knie (Scharnier mit Winkelbereich), vier Fäden zum Spielkreuz, zwei Füße auf dem Boden. Derselbe XPBD-Schritt (Müller u. a. 2020, ein Durchlauf je Substep, 240 Hz, vier Substeps) ist zweimal geschrieben:

- `41-marionette-rig.fuga`: das Rig, gemeinsam (nur Daten)
- `41a-marionette-pga.fuga`: Motoren, Linien, Forques
- `41b-marionette-klassisch.fuga`: Vec3 und Quaternionen

Daneben gibt es für beide eine lauffähige Python-Referenz mit denselben Zahlen; sie liegt vorerst außerhalb des Repositorys (Gespräch vom 19.12.2026). Sie zeigt, dass die beiden Fassungen dasselbe rechnen; die Fuga-Programme sind Zeile für Zeile aus ihr übertragen. `fuga_check.py` aus `probe/v2` meldet für die drei Programme keinen Fehler mehr, nur die erwarteten Doppelungen der beiden Fassungen und Köpfe ohne Signatur (Bibliothek, `pga-gen`). Vorher fand es ein fehlendes `:init` am Leser des Ports (E-PORT-02).

## 1 Rechnen beide dasselbe?

Ja. Die Unterschiede kommen aus dem Update der Pose (getrennte Lage und Drehung gegen Motor), sie sind zweiter Ordnung:

| Prüfung | Ergebnis |
| --- | --- |
| freier Körper, 1 s, ohne Schwerkraft | Achsen gleich bis 1e-11; Lage 4,5e-4 m (Integrator, erster Ordnung pro Schritt verschieden) |
| eine Korrektur über ein Gelenk, 20 zufällige Lagen | Achsen gleich bis 2e-14; Lage 3e-4 m, bei zehnmal kleinerem Fehler 3e-6 m (quadratisch) |
| ganze Marionette, Abstand der Bahnen | 0,25 s: 8e-6 m; 0,5 s: 2e-5 m; 1 s: 1e-3 m; danach bis 0,1 m (Bodenkontakt verstärkt) |
| dasselbe mit 16 statt 4 Substeps | 0,5 s: 1,5e-6 m; 1 s: 1,4e-4 m (die Fassungen laufen zusammen) |
| schlimmste Restfehler über 3 s, klassisch | Gelenk 2,3 mm, Scharnier 9,0 mrad, Swing 8,0 mrad, Faden 0,007 mm, Boden 0 |
| schlimmste Restfehler über 3 s, PGA | Gelenk 2,7 mm, Scharnier 6,3 mrad, Swing 8,9 mrad, Faden 0,004 mm, Boden 0 |

## 2 Zählung

| | PGA (41a) | klassisch (41b) |
| --- | ---: | ---: |
| Codezeilen gesamt | 93 | 115 |
| davon eigene Mathematik (Typen, Masse) | 8 | 27 |
| davon Solver (Korrektur, Gelenke, Schritt) | 64 | 71 |
| davon Islands und Zeichnen | 15 | 15 |
| `defop` / `defrecord` | 16 / 3 | 20 / 4 |
| Korrekturfunktionen | 1 | 2 |
| Formeln für die wirksame Masse | 1 (`power`) | 2 |
| Operatoren von außen (Bibliothek, erzeugt) | 53 | 31 |
| davon nur in dieser Fassung | 25 | 3 |
| Stellen, an denen `*` zwei Typen bräuchte | 7 (Float mal Rate oder Line) | 0 |
| Fehler beim Schreiben der Referenz, bis sie lief | 4 | 0 |
| Laufzeit der Python-Referenz, 3 s | 5,0 s | 0,5 s |

Die Laufzeit misst nur generische Multivektoren in Python. Erzeugter, dünn besetzter Code dürfte in derselben Größenordnung liegen wie der klassische; gemessen ist das nicht, und für die Entscheidung zählt die Zeile hier nicht.

Die 25 Namen, die nur PGA braucht: `angular`, `cross-lines`, `direction`, `dot-lines`, `force`, `forque`, `gyro`, `join`, `linear`, `moment`, `motor-step`, `norm`, `normalize`, `ortho`, `plane`, `point`, `polar`, `rate`, `rate-part`, `reverse`, `sandwich`, `scalar`, `to-vec3`, `translator`, `wedge-scalar`. Sechs davon (`force`, `moment`, `linear`, `angular`, `forque`, `rate`) sind Zugriffe für die Trägheit in Koordinaten. Die klassische Fassung braucht von außen nur, was Vec3 schon hat, und schreibt Quaternionen und `cross` selbst (27 Zeilen).

## 3 Befunde

| Nr. | Befund | Programm |
| --- | --- | --- |
| M41.1 | Ein Gelenk nennt seine Körper als Index; der Solver ist ein `fold` über die Gelenke mit `at!` und `set-at` auf der Liste der Körper, wie das Seil in `33`. Beide Fassungen hängen damit an Bibliothek Teil 2. | `41` |
| M41.2 | Rate und Linie haben dieselben sechs Zahlen, sind aber zueinander dual: Eine Linie als Forque ist eine Kraft entlang der Linie, als Rate eine Drehung um sie. Die Python-Referenz hat das zuerst verwechselt (Drehung um die Gelenkachse als Forque eingesetzt) und ist explodiert. Getrennte Typen `Rate` und `Line` machen den Fehler zum Typfehler. Preis: `gyro` (Rate mal Line) und `inertia` (Rate nach Line) überqueren die Typgrenze. | `41a` |
| M41.3 | Eine Korrektur für alles: Gelenk und Faden liefern die Linie als Join zweier Punkte (Abstand und Richtung in einem), der Boden die Senkrechte durch den Punkt (`ortho`), ein Winkel die ideale Linie (`polar`). Die wirksame Masse ist eine Formel (`power`). | `41a` |
| M41.4 | Im GPU-Slot steht ein Motor (`sandwich`) bzw. ein Quaternion (`q-rotate`). Beides verlangt eigene Records und `defop`s nach WGSL (N22.5); die Fassungen unterscheiden sich darin nicht. | `41a`, `41b` |
| M41.5 | Bibliothek Teil 1 hat Vec3 ohne `cross`; Quaternionen gibt es nicht. Die klassische Fassung schreibt sieben Operatoren selbst. | `41b` |
| M41.6 | Position und Winkel sind zwei Korrekturen mit je eigener Formel für die wirksame Masse und eigenem Update. | `41b` |
| M41.7 | Winkel zwischen Richtungen sind in PGA umständlicher: Für Scharnier und Swing werden Linien durch den Gelenkpunkt gebaut, nur um ihren Winkel zu messen. Mit Vektoren ist das `cross` und `dot`. | `41a` |
| M41.8 | Von den vier Fehlern in der PGA-Referenz lagen drei in Vorzeichen der Bibliothek (Vorzeichen von `polar`, Richtung des Kommutators, Vorzeichen des Winkels am Knie), einer im Gebrauch (M41.2). Eine erzeugte, getestete Bibliothek mit festen Konventionen nimmt die ersten drei dem Programm ab. | `41a` |

## 4 Was das für NR-41 heißt

Weniger als vermutet. Mit einem Typparameter je Interface (Antwort A) geht alles, was 41a braucht:

- `sandwich` über Punkt und Linie: `(definterface Move [t] (sandwich [(m Motor) (x t)] -> t))`, ein Typparameter, Motor steht fest.
- Skalieren: `(definterface Scale [t] (scale [(x t) (s Float)] -> t))`.

Offen bleibt nur, ob `*` zugleich Motor mal Motor und Float mal Rate heißen darf. Das ist Schreibweise, nicht Machbarkeit.

## 5 Ergebnis

PGA spart im Solver etwa ein Fünftel der Zeilen und eine Korrekturfunktion, und die Konstruktion der Constraints ist geometrisch sauberer (Join, Senkrechte, Polare). Dafür braucht es 25 Namen mehr von außen, eine erzeugte Bibliothek mit festen Konventionen und getrennte Typen für Rate und Linie. Ohne die beiden letzten ist PGA fehleranfälliger als die klassische Fassung; mit ihnen etwa gleich.

Die Vermutung, mit PGA schrumpfe das Vokabular auf wenige Operatoren, hält nicht: Für die Marionette sind es rund 15 Verben der Algebra und sechs Zugriffe für die Trägheit.

Empfehlung an NJ: GA als Bibliothek, nicht als Voraussetzung. Die Marionette lässt sich in beiden Fassungen schreiben; ob PGA sich lohnt, entscheidet die Menge an Geometrie in den Programmen (Treffer, Kontakt, Projektion, Kurven aus Motoren), nicht die Physik allein. Voraussetzung für PGA: `pga-gen` erzeugt und mit Tests der Vorzeichen, `Rate` und `Line` als eigene Typen, `at!` und `set-at` in Bibliothek Teil 2.
