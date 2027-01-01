# Stafftype

Music engraving in Rust. Write a score as UTF-8 text, render standalone SVG, and export multi-page PDF scores and individual parts with Typst.

[Italiano](#italiano) · [English syntax guide](Stafftype-Grammar.md) · [Grammatica italiana](Stafftype-Grammatica.md) · [Examples](examples) · [Font licenses](FONTS.md)

## Quick start

Use a stable Rust toolchain supporting edition 2024. The engine has no external Rust dependencies. Install the Typst CLI on your PATH for PDF export.

```sh
cargo test --locked
cargo build --release --locked
target/release/stafftype --svg examples/edizione-1000/Peso.stf > study.svg
target/release/stafftype --profile print --pdf examples/edizione-1000/Passaggi.stf > piano.pdf
target/release/stafftype --parts-dir parts examples/edizione-0920/Duetto.stf
```

This short example groups two hands into a single piano part. The x placeholders let the other hand play under a shared beam.

```text
P: Piano
V: MD
!x!xxCE !x!GExx |]
V: MS bass
C,G,xx xxG,C, |]
```

Try [cross-staff beams](examples/edizione-1000/Passaggi.stf), [nested tuplets](examples/edizione-1000/Gruppi.stf) and [multiple verses](examples/edizione-1000/Strofe.stf). Cross-staff beams currently require equal subdivisions and one complementary voice per hand. Check page turns and crowded passages before printing.

## Italiano

Stafftype compila partiture testuali in SVG e PDF vettoriali. Per iniziare prova i comandi qui sopra. Per i PDF serve Typst. La [grammatica](Stafftype-Grammatica.md) descrive sintassi, durate, voci, segni e impaginazione.

Per le parti singole prova queste impostazioni prima della musica.

```text
S: part-size: 6.27mm
S: part-pitch: 25.3mm
S: weight: light
```

Il primo valore indica l’altezza del pentagramma estratto. Il secondo esprime il passo desiderato tra le prime linee di due sistemi singoli. Il motore conserva lo spazio necessario per le indicazioni musicali. Per un tratto più marcato usa `regular`.

## Public edition 1.0.0

This repository contains the engine and CLI. The public profiles use the same Bravura-derived outlines. Print and Vintage share the same settings here. The private macOS application, research editions and experimental fonts are excluded.

The [MIT license](LICENSE) covers the code. [Font data](FONTS.md) remains under the SIL Open Font License 1.1.
