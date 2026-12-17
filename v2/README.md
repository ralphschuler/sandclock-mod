# Sandclock v2: lokaler Himmel

Das ist eine eigenständige neue JSON-/Rhai-Mod. Die bisherige Mod im Repo-Hauptordner bleibt so wie sie ist. Demo: 1280 × 400 Pixel im Querformat. Entwickelt für die neue Script-API; den getesteten Host-Commit findest du in `engine-pin.txt`.

## Starten

Vom Hauptordner der Mod aus, mit einem separat ausgecheckten `sand-engine`:

```sh
git -C ../sand-engine checkout "$(cat v2/engine-pin.txt)"
cargo build --manifest-path ../sand-engine/native/Cargo.toml --locked --bin sand-host
../sand-engine/native/target/debug/sand-host --mod-window "$PWD/v2/sky"
```

Ohne Fenster mit einer festen Uhrzeit:

```sh
../sand-engine/native/target/debug/sand-host --mod-event "$PWD/v2/sky" runtime.update '{}' --at-unix 1797649200
```

## Aufbau und Grenzen

- In `sky/settings.json` kannst du Standort (geografischer Breitengrad und östlicher Längengrad), Farbpalette, Horizont und Umgebungslicht ändern. Der Standard ist ungefähr Erkner, keine genaue Adresse. `scene.json` beschreibt die Anzeige; `scripts/sky.rhai` berechnet die Positionen. Der Mod benutzt den allgemeinen Lebenszyklus-Hook `runtime.update` ohne Uhrzeit-Payload und liest bei Bedarf mit `unix_seconds()` UTC-Sekunden. In `mod.json` deklariert er dafür nur `time.read`. Datum, Koordinaten und sämtliche Himmelslogik bleiben im Mod; eine lokale Zeitumstellung ändert die Simulation nicht. Eine Uhrenanzeige ist noch nicht enthalten.
- Sonnen- und Mondposition entstehen aus Umlaufbahnen statt aus einem Tages-Timer. Dämmerung wird aus der Sonnenhöhe abgeleitet. Sichtbarkeit und beleuchteter Mondanteil werden getrennt berechnet; der Mond kann zeitweise tagsüber sichtbar sein.
- Der Mond wird topozentrisch angenähert (Beobachter auf kugelförmiger Erde). Die Scheiben verwenden das goldene V1-Pigment `#FFEFA8`, den V1-Radius von 42 Pixeln und dessen Zwei-Kreis-Silhouette. Der Ausschnitt wird dem berechneten beleuchteten Flächenanteil angepasst und an der Richtung zur Sonne ausgerichtet. Das ist Pixelgrafik, keine präzise Darstellung des Mondreliefs. Die Zustandswerte sind davon unabhängig. Kein Ersatz für eine Ephemeride, keine Vorhersage von Finsternissen und noch kein lokaler Geländehorizont. Der Script-Zeitraum ist 2000–2099.
- Kein Netzwerk, Wetter oder Spielstand erforderlich. Wetter bleibt der nächste unabhängige Mod-Baustein. Für die spätere Welt kann das Umgebungslicht über die gleiche Szenenbindung mit einem separaten Material-Core verwendet werden.

## Prüfen

`python3 v2/checks/sky.py <sand-host> v2/sky` testet die Eckpunkte über den gleichen `runtime.update`-Hook wie das Fenster. `--at-unix` kontrolliert nur den Host-Zeitgeber für reproduzierbare Tests, nicht die Ereignisdaten. CI führt zusätzlich den alten Daten-Mod im Offline-Check aus und rendert feste 1280 × 400-Szenen mit dem echten Host als PNGs.

Grundlagen und Referenzen: [Schlyters niedrig aufgelöste Orbitalberechnung](https://www.stjarnhimlen.se/comp/ppcomp.html), [NOAA-Konvention zum Sonnenaufgang](https://gml.noaa.gov/grad/solcalc/calcdetails.html), [US Naval Observatory: Mondphasen 2026](https://aa.usno.navy.mil/api/moon/phases/year?year=2026) und [Erkner: saisonale Tageslicht-Referenzen](https://weatherspark.com/s/75971/3/Average-Winter-Weather-in-Erkner-Brandenburg-Germany). Die Tests am Horizont prüfen Zeitfenster statt einzelner Minuten.


### Woher kommen die aktuellen Daten?

Die aus Rhai gelesene UTC-Systemzeit plus die ungefähren Ortskoordinaten reichen für
den laufenden Himmel. Beleuchteter Anteil, Phasenname und Entfernung in km sind
geozentrische Näherungen und nicht vom Beobachterstandort abhängig. Azimut,
Höhe und Horizontsichtbarkeit variieren mit Standort und Zeit. Der
Phasenname ist eine Klassifizierung, kein exakter Zeitpunkt für einen
Phasenwechsel. Der Mod kann nicht auf das Netzwerk zugreifen.

Zum unabhängigen Nachschlagen gibt es [USNO Sun and Moon Data for One Day](https://aa.usno.navy.mil/data/api)
(Tageswerte, Auf-/Untergang und Beleuchtung am Ortsmittag) und
[JPL Horizons](https://ssd.jpl.nasa.gov/horizons/manual.html)
(Beobachter-Ephemeriden für konkrete Zeitpunkte). Diese sind keine Laufzeitabhängigkeiten.
Die V1-Form entstammt dem vorhandenen [Renderer](https://github.com/ralphschuler/sand-engine/blob/90ffb9c725d91adc0fc4b48e6c146194adbf547c/native/src/dunes.rs)
und der Palette des bestehenden Mods. Die Form und Berechnung sind Mod-Code, keine Logik der Engine.
