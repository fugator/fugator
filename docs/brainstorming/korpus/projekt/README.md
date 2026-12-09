# Korpus: ein großes Projekt

Gerüst einer ganzen Show ("Kopffarben Abend") über mehrere Module. Die Dateien sind kurz, weil es um den Aufbau geht: wer definiert was, wer benutzt wen, wo liegt `main`.

```
projekt/
  fugator.toml          Projektdatei: Name, Wurzelmodul, Venues, Bibliotheken
  show.fuga             Wurzel: bindet alles zusammen, enthält die Ausgabe
  venue-studio.fuga     Venue für die Probe
  venue-tour.fuga       Venue für die Bühne
  controls.fuga         alle Controls der Show
  welt.fuga             Island mit der Leinwand
  klang.fuga            Island für Ton
  szenen/malen.fuga     Szene als Operator
  szenen/sturm.fuga
  szenen/finale.fuga
  lib/pinsel.fuga       Bibliothek: Zeichnen
  lib/fx.fuga           Bibliothek: Effekte
  licht.fuga            Lampen, Gruppen
  ablauf.fuga           Cues, Presets
  pult.fuga             Bindungen und Bedien-Oberfläche
  tests/szenen.fuga     Tests
```

Befunde stehen in den Dateien als `BEFUND P.n`.
