# Font data

The MIT license covers the Stafftype source code. The font data under assets retains the SIL Open Font License 1.1, including its naming and redistribution conditions. Keep both notices with redistributed binaries.

| Source | Stafftype data | License and attribution |
| --- | --- | --- |
| [Bravura](https://github.com/steinbergmedia/bravura) | Music outlines and metrics in smufl.tsv, ink.tsv and marks.tsv | [Steinberg Media Technologies GmbH](assets/Bravura-OFL.txt) |
| Libertinus Serif, Academico, Crimson Pro | Text outlines, metrics and subset packs for StafftypeTextL, StafftypeTextA and StafftypeTextC | [Authors and full OFL](assets/fonts/NOTICE.txt) |

The music tables contain 51 core symbols and 19 additional marks, including precomposed dynamics. To rebuild them, install Python fontTools and run `python3 tools/bravura.py /path/to/Bravura.otf`. The build itself uses the checked-in tables. No local font installation is required.

## Stafftype Classica

[Stafftype Classica](https://github.com/danilorussosax/stafftype-classica) is a separate SMuFL music font with 760 symbols, distributed under the SIL Open Font License 1.1. It combines original designs, glyphs from Sebastian and glyph outlines from G. Henle Verlag editions, used with permission. This repository does not contain the font or its outlines, and the public engine does not use it.

## Italiano

I dati tipografici mantengono la licenza SIL OFL 1.1. Conserva gli avvisi di attribuzione e le licenze quando distribuisci il programma. Tutti i simboli musicali, comprese le dinamiche, provengono da Bravura. I profili regolano i parametri grafici mantenendo gli stessi contorni. Il nome storico dell’opzione di curvatura indica una geometria delle legature.

[Stafftype Classica](https://github.com/danilorussosax/stafftype-classica) è un font musicale SMuFL distribuito a parte con licenza SIL OFL 1.1. Unisce disegni originali, glifi di Sebastian e tracciati delle edizioni G. Henle Verlag, usati con permesso. Questo repository non contiene il font né i suoi tracciati e il motore pubblico non lo usa.
