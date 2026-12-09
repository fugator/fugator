# Was der Korpus noch nicht abdeckt

Stand 30.11.2026, nach 17 Programmen. Wichtigkeit A: gefährdet Kern oder Entscheidungen, B: Bibliothek oder spätere Stufe, C: Rand.

## Kern und Sprache

| Nr | Lücke | Prüft | Wichtigkeit |
| --- | --- | --- | --- |
| 1 | Klang erzeugen: Oszillator, Filter, Stimmen, MIDI-Noten, Audio-Ausgang. `prev` pro Sample in einer Island mit Block-Takt. | E1 Takt-Regel, E3 Stimmen | A |
| 2 | Fehler und Ersatz: Datei fehlt, Gerät weg, NaN im Shader, Kamera liefert nichts. `try`, Fehlerstatus, Ersatzbild. | Mechanismus Fehlerstatus (bisher ohne Programm) | A |
| 3 | Hot-Swap als Paar: dasselbe Programm vorher und nachher (Feld im Record dazu, Operator umbenannt, `:key` geändert). | Identität, Migration | A |
| 4 | Fehlerkorpus: Programme, die `check` ablehnen muss, mit erwarteter Meldung (Kreis ohne `prev`, `prev` im Delegate, Größen ungleich, `:exact` auf GPU). | alle Regeln, Reparatur durch LLM | A |
| 5 | Ablauf als Skript: "blende ein, warte 2 s, dann A, danach B". `defprocess`, `lifecycle`, `switch`, `repeat`, `try`, `defsignal` kommen im Korpus nicht vor. | Umschreibungen | A |
| 6 | Eigene Zahlentypen: Multivektoren (PGA) als Record mit Operatoren über Interfaces, in Partikeln und im Shader. | Generics, Texel-Typen, Lifting | A |
| 7 | Auswege: ein Operator in WGSL, ein nativer Operator in Rust oder WASM, im Programm deklariert und benutzt. | "Fuga vor WGSL vor Rust" | A |
| 8 | Datenstrukturen: Map, Option, Sortieren, Gruppieren, Baum mit Rekursion (L-System). | Typen, Rekursion | B |
| 9 | Delegates als Parameter eigener Operatoren, auch mit Zustand. | Gruppe 3 | A |

## GPU

| Nr | Lücke | Prüft | Wichtigkeit |
| --- | --- | --- | --- |
| 10 | 3D-Szene: Meshes, Instanzen, Kamera, Licht, Schatten, Material, glTF. Bisher gibt es nur Raymarching. | Gruppe 2 Entscheidung 4, Zeichen-Operatoren | A |
| 11 | Nachbarn in einer Sammlung: Schwarm mit Nachbarsuche. | Gruppe 2 Entscheidung 3, Doppel-Buffer | A |
| 12 | Kette mit wechselnden Größen: Bloom über eine Pyramide. | Gruppe 2 Entscheidung 1 und 2 | A |
| 13 | Auswertung auf der GPU: Histogramm, Scopes, Sortieren, Readback für Entscheidungen. | Gruppe 2 Entscheidung 2 | B |
| 14 | Feste Simulationsschritte, entkoppelt vom Bildtakt. | Takt, Islands | B |

## Bühne und Geräte

| Nr | Lücke | Prüft | Wichtigkeit |
| --- | --- | --- | --- |
| 15 | LED-Mapping: Pixel auf Universen, mehrere Wände im Raum, Blickpunkt (LED-Raum in U-Form). | Venue, Ausgänge | A |
| 16 | Protokolle: OSC ein und aus, MIDI-Noten, JSON über WebSocket, Texturen teilen (NDI, Spout). | Actors, Ports | B |
| 17 | Mapping auf Objekte: Warp und Kalibrierung als Programm, nicht nur als Datei. | Venue | B |
| 18 | Modelle mit Verzögerung: Pose, Segmentierung, Bildmodell als Stream. | Streams | C |

## Show und Betrieb

| Nr | Lücke | Prüft | Wichtigkeit |
| --- | --- | --- | --- |
| 19 | Springen in der Zeit: Timeline scrubben oder zu Cue 12 springen, während Simulationen Zustand haben. | Zustand gegen Zeitachse | A |
| 20 | Mehrere Playbacks zugleich, Operator greift mit `:live` ein, parken, Vorschau. | Arbitration (L4) | A |
| 21 | Cluster ernsthaft: Ausfall eines Rechners, gemeinsamer Start, Bild-Sync. Programm 11 hat vier Nodes. | L5 | B |
| 22 | Speichern und Laden: Julias Bild als Datei, Zähler über Neustarts, Export als Video ohne Echtzeit. | Persistenz, Replay | B |
| 23 | Bedienung: Multitouch, Auswahl im Bild, Texteingabe. | Eingabe | B |
| 24 | Schrift: Text setzen, Layout, Untertitel. | Bibliothek | B |
| 25 | Lastgrenze: zu langsamer Frame, Qualität senken, Medien vorladen. | Laufzeit | B |

## Maßstab

| Nr | Lücke | Prüft | Wichtigkeit |
| --- | --- | --- | --- |
| 26 | Ein großes Projekt: 30 Module, 2000 Zeilen, eine ganze Show. Alle Programme haben bisher unter 170 Zeilen. | Module, Namen, Graph-Navigation | A |
| 27 | Änderungsaufgaben: "füge ein Control hinzu", "lass es auf Ton reagieren" als kleinste Änderung an einem bestehenden Programm. | IDs, Diffs, LLM-Arbeitsweise | A |

## Stand 30.11.2026, abends: alle Lücken haben ein Programm

| Lücke | Programm |
| --- | --- |
| 1 Klang | `18-klang.fuga` |
| 2 Fehler | `19-fehler.fuga` |
| 3 Hot-Swap | `20a-hotswap-vorher.fuga`, `20b-hotswap-nachher.fuga` |
| 4 Fehlerkorpus | `fehler/` (20 Fehler, 6 Warnungen) |
| 5 Ablauf als Skript | `21-ablauf.fuga` |
| 6 Eigene Zahlentypen | `22-pga.fuga` |
| 7 Auswege | `23-auswege.fuga` |
| 8 Datenstrukturen | `31-daten.fuga` |
| 9 Delegates | `24-delegates.fuga` |
| 10 3D-Szene | `25-szene3d.fuga` |
| 11 Schwarm | `26-schwarm.fuga` |
| 12 Bloom | `27-bloom.fuga` |
| 13 Auswertung auf der GPU | `32-scopes.fuga` |
| 14 Feste Schritte | `33-schritte.fuga` |
| 15 LED-Mapping | `28-ledraum.fuga` |
| 16 Protokolle | `34-protokolle.fuga` |
| 17 Einmessen | `39-kalibrierung.fuga` |
| 18 Modelle | `40-modell.fuga` |
| 19 Springen | `29-springen.fuga` |
| 20 Playbacks | `30-playbacks.fuga` |
| 21 Cluster | `38-ausfall.fuga` |
| 22 Speichern | `35-speichern.fuga` |
| 23, 24 Bedienung, Schrift | `36-bedienung.fuga` |
| 25 Lastgrenze | `37-last.fuga` |
| 26 Großes Projekt | `projekt/` (16 Dateien) |
| 27 Änderungsaufgaben | `aenderungen/aufgaben.md` |

Die Programme sind geschrieben, nicht ausgeführt. Befunde entstehen beim Schreiben; was erst ein Compiler findet, fehlt. Die Formen in 19, 21, 23 und 38 sind geraten, weil dort nichts festgelegt war.
