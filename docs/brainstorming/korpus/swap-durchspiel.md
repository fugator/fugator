# Hot-Swap am Korpus durchgespielt

Stand 30.11.2026. Grundlage ist die einfache Regel aus ND-1: Zwischen zwei Ticks überlebt nur der Wert der `prev`-Zellen (und was eine Zelle in anderer Gestalt ist). Zugeordnet wird über den im Körper eindeutigen Namen und den Weg durch die Instanzen.

## Bestandsaufnahme

In den 41 Programmen und 16 Projektdateien gibt es zusammen 45 Zellen. Kein Programm hat mehr als sieben. 14 Programme haben in ihrer Bild-Island gar keine: 01 (Bild), 05, 09, 10, 11, 12, 13, 14, 21, 23, 25, 27, 30, 31. Dort ist jede Änderung ohne Folgen für den Zustand.

Kein Name, der Zustand trägt, kommt in einem Körper zweimal vor. Die Regel "eindeutig im Körper" verletzt der Korpus nirgends.

## Durchgespielte Änderungen

| Programm | Zellen | Änderung | Ergebnis |
| --- | --- | --- | --- |
| 01 Julia | `world/strokes` (Bestand) | Control hinzufügen, Bild-Pipeline umbauen | nichts betroffen, das Bild hat keinen Zustand |
| | | Kommando `Undo` im `fold` ergänzen | bleibt, Name gleich |
| | | `strokes` in `leinwand` umbenennen | bleibt, gleiche Definition unter anderem Namen |
| | | Leinwand in eine eigene Island verlegen | Swap wird abgelehnt, bis `Moved` dasteht |
| | | `Stroke` bekommt ein Feld | Migration, ND-2 |
| 02 Partikel | `main/ps` | Kräfte ändern, in `if` setzen | bleibt |
| | | Kapazität ändern, Feld in `Particle` | ND-2 |
| | | zweites System durch Kopieren | Kopie braucht einen anderen Namen und ist neu |
| 03 Foyer | `glow` pro Besucher, Zellen in `retain`, Automat `Modus` | Schlüssel-Ausdruck ändern | Instanzen neu (E3) |
| | | Zustand `party` im Automaten ergänzen | aktueller Zustand bleibt, über seinen Namen |
| 04 Audio | `main/kick`, nativer Zustand in `onset-detect` | Schlag-Erkennung in Operator herausziehen | neu; klingt in 200 ms ab; mit `Moved` bleibt es |
| 06 Reaktion | `main/ab` | Auflösung ändern | bleibt, Raster wird umgerechnet (E9) |
| 07, Projekt | Instanzen `malen`, `sturm`, `finale` unter `pic`; Blendzustand von `xfade` | Szene einfügen, Zweige umsortieren | andere Szenen bleiben |
| | | Szene umbenennen, Körper gleich | bleibt, gleiche Definition |
| | | Enum-Fall umbenennen | Blendzustand neu; kein falscher Eintritt (Regel zu `entered?`) |
| 08 smooth | `cur` in jeder Instanz | Formel im Operator ändern | alle Instanzen behalten `cur` |
| | | `cur` im Operator umbenennen | bleibt in allen Instanzen |
| 16 Abend | `ablauf/betrieb`, `ablauf/saal`, `main/b`, `main/v`, Instanzen unter `akt-bild` | Akt `Zugabe` ergänzen | bleibt |
| | | Akt entfernen, in dem die Show gerade steht | Wert von `betrieb` wird ungültig, ND-2 |
| 18 Klang | `voices`; pro Stimme `lvl`, `ic1n`, `ic2n`, `ph`; `cur` in `fc` | Filter gegen anderen Operator tauschen | Filterzustand neu, hörbar als Knacken |
| | | zweiten Oszillator ohne Namen davor einfügen | Phasen verrutschen um eins; `check` rät zu Namen |
| 20a → 20b | `dots`, `g`, `trail` | Operator umbenannt und geändert, mit `:was` | `g` bleibt |
| | | `dots` → `punkte`, zugleich geändert | neu; alter Wert in der Ablage; Probelauf schlägt `:was dots` vor |
| | | `trail` von Farbe auf Zahl | unverträglich, ND-2 |
| 21 Ablauf | Schritt und Wartezeit des laufenden Prozesses | Schritt vor dem aktuellen einfügen | **offen:** Schritte haben keine Namen |
| 24 Delegates | `x` in jeder Instanz von `feedback` | Delegate ändern | bleibt; Delegates haben keinen Zustand |
| 25 Szene | keine | alles | ohne Folgen |
| 29 Springen | `ps`, `x` | wie 02 | wie 02 |
| 32 Scopes | `cur` in `ruhig`, Zellen in `time-true` und `rising` | `(when (rising …))` auf oberster Ebene einfügen | Aufrufe ohne Bindung heißen nach dem Körper und ihrer Nummer |
| 36 Bedienung | `karten` (Bestand), `name` | Karte bekommt ein Feld | ND-2 |

## Was dabei aufgefallen ist

- **D1.** Aufrufe mit Zustand auf oberster Ebene eines Körpers haben keine umgebende Bindung (`(when (rising lange) …)` in 32, der letzte Ausdruck eines Operators wie `(nachleuchten 0.9)` im Projekt). Sie heißen nach dem Körper, dem Operator und ihrer Nummer.
- **D2.** Ein laufender Prozess (`defprocess`, 21 und 39) steht an einem Schritt, und Schritte haben keine Namen. Fügt man davor einen ein, stimmt die Nummer nicht mehr. Das ist die eine Stelle, an der der Zustands-Swap einen Vergleich von Folgen braucht, oder der Prozess beginnt bei Änderung neu.
- **D3.** Das Muster `(let [x (… (prev x …))] x)` benutzt oft den Namen `x`. Zweimal im selben Körper ist das ein Fehler nach der Regel "eindeutig". Besser trägt die äußere Bindung den Zustand: `spur (… (prev spur …))`.
- **D4.** Am meisten Zustand steckt in Operatoren der Bibliothek (`smooth`, `retain`, `time-true`). Für sie zählt, an welche Bindung der Aufruf gebunden ist.

## Wo der Vergleich ganzer Bäume gebraucht wird

Nicht beim Zustand, aber an diesen Stellen, und dort als ein gemeinsamer Baustein (Hashes über Teilbäume plus Zuordnung):

| Verwendung | Was ein Irrtum kostet |
| --- | --- |
| Lage der Nodes im Graph-Editor über Textänderungen hinweg | Node wird neu angeordnet |
| Übersetzen nur dessen, was sich geändert hat; Vorrat übersetzter Shader | nichts, höchstens Zeit |
| Rechnen nur bei Änderung (Gruppe NF) | nichts, höchstens Zeit |
| Bericht und Diff für Mensch und LLM: was hat der Swap geändert | Lesbarkeit |
| Vorschläge im Probelauf: welche neue Zelle sieht einer verschwundenen ähnlich | ein Mensch bestätigt |
| Position eines laufenden Prozesses (D2) | Prozess beginnt neu |
| Zusammenführen gleichzeitiger Änderungen (Operator speichert einen Cue, während ein LLM schreibt) | Konflikt wird gemeldet |
