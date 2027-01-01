# Stafftype 1.0 · Language reference

[Italian edition](Stafftype-Grammatica.md) · [Build instructions](README.md) · [Example scores](examples) · [Formal grammar](#7-formal-grammar)

Save the following line as `study.stf` in UTF-8. Each letter is a note. Spaces split the eighth notes into groups of four.

```stafftype
CDEF GABc | cBAG FEDC |]
```

From the project directory, after building the release executable, run

```sh
target/release/stafftype --svg study.stf > study.svg
target/release/stafftype --pdf study.stf > study.pdf
```

Open the SVG in a browser. PDF export also requires the Typst CLI on your PATH. Stafftype borrows some notation from [ABC](https://abcnotation.com/wiki/abc:standard:v2.1) and has its own document structure. Save scores as `.stf`.

## Compact notation

The first meaningful line selects the syntax. A field such as `T:` starts compact notation. A declaration such as `title "Duet"` starts long form. Use one header format per file.

```stafftype
T: Duet
M: 4/4
K: G
V: Violin
G2 A2 B2 c2 | B4 G4 |]
V: Cello clef=bass
G,4 D,4 | G,8 |]
```

- `T:` and `C:` give the title and composer. `M:`, `L:`, `K:` and `Q:` set the meter, note unit, key and tempo. Use one `S:` per style property, for example `S: weight: light`.
- Put global fields before the music and the first `V:`. Each `V:` starts or resumes a named staff at concert pitch. Keep its original options. Write `clef=alto` or `instrument=alto` explicitly. The same applies to tenor (E110).
- A staff defaults to `concert` unless its name is a recognized instrument. Short options such as `V: Vc bass` and `V: Cl clarinet` are valid.
- `P:` names an exportable part and groups exactly two staves under a brace. For [cross-staff beams](examples/edizione-1000/Passaggi.stf), place `!x!` on the upper staff for four attacks or `!x8!` for eight. Match each note with an invisible `x` of equal duration in the other hand. Use equal subdivisions throughout.
- Follow a line of music with up to 16 consecutive `w:` lines, one per verse. Give each note or chord one syllable or a placeholder `*`. Rests take no syllable (E111).

## 1. A first score

```stafftype
title "Legato and staccato"
composer "Danilo Russo"
instrument alto
pitch written
key G
meter 4/4
unit 1/8
tempo 96

@text("Dolce") @p (GABc d2 c2) | @cresc (BAGF E2 D2) |
@f .G.A.B.c .d.c.B.A | @dim G4 @p G4 |]
```

This alto saxophone part is in written G major. The key signature makes F sharp in bar 2. The crescendo runs from B to the first G in bar 3. The diminuendo covers the first half of the final bar.

## 2. Document structure

Put declarations first, in any order, once per field and one per line. An optional `style` block follows. Write at least one bar of music, either directly or inside a `score` block.

| Field | Default | Meaning |
|---|---|---|
| `title`, `composer` | Empty | Double-quoted text |
| `instrument` | `concert` | Instrument for a single melody |
| `pitch` | `written` | Use `concert` for sounding pitches and keys |
| `clef` | `treble` | Initial clef unless overridden locally |
| `key` | `C` | Tonic and mode, e.g. `Bb`, `F#m`, `Gm` |
| `meter` | `4/4` | Bar length and time signature |
| `unit` | `1/8` | Base length of notes, chords and rests |
| `tempo` | `120` | Quarter notes per minute, including compound meters |

For a multi-instrument score, declare `pitch concert` and omit the global `instrument`. Each part specifies its own instrument.

### Lexical conventions

Keywords are case-sensitive. Separate each field name from its value with spaces or tabs. Adjacent pitch letters denote separate notes. CRLF and CR become LF. Blank lines are allowed. A percent sign outside a string comments out the rest of the line. In music, a newline acts like a space. System breaks are a layout decision.

Strings fit on one line. Escape quotes as `\"` and backslashes as `\\`. A percent sign in a string is literal.

## 3. Writing music

### Pitch and accidentals

| Input | Meaning |
|---|---|
| `C D E F G A B` | C4 (middle C) through B4 |
| `c d e f g a b` | C5 through B5 |
| `C,`, `C,,`, `c'` | C3, C2, C6 |
| `^F`, `_B`, `=E` | F sharp, B flat, E natural |
| `^^C`, `__A` | C double sharp, A double flat |

Each comma lowers the pitch one octave. Each apostrophe raises it one octave. Do not mix the two on a note. An accidental overrides the key signature for that letter and octave in the same voice until the barline, including inside chords. In G major the fragment `=F F f F | F` gives F4 natural, F4 natural, F5 sharp, F4 natural and F4 sharp.

### Rhythm and beams

Multiply the unit by the duration suffix and any tuplet factors. Stafftype uses exact fractions of a whole note. The default multiplier is 1.

| With `unit 1/8` | Length | Note |
|---|---|---|
| `C/2` or `C/` | 1/16 | Sixteenth |
| `C` | 1/8 | Eighth |
| `C3/2` | 3/16 | Dotted eighth |
| `C2` | 1/4 | Quarter |
| `C3` | 3/8 | Dotted quarter |
| `C4` | 1/2 | Half |
| `C8` | 1 | Whole |

Use `z` for a rest and `x` or `@skip z` for an invisible rest. An invisible rest takes no other markings. Place a chord duration outside the brackets. For example, `[CEG]2` lasts one quarter note. Include at least two distinct pitches and only one spelling of a given letter in each octave.

Adjacent short notes beam together. Compare `CDEF` with `CD EF`. Both have the same rhythm, but the latter has two beams. Spaces, rests, barlines and notes of a quarter or longer break beams. Slurs and articulations alone do not. A leading dot marks staccato. Use a multiplier for dotted values.

### Bars, repeats, slurs and ties

- End every bar with `|`, a double bar `||`, a repeat boundary or a final `|]`. The final barline belongs at the end of a part.
- `|: … :|` plays twice. The opening sign may also close the preceding bar. The closing sign ends the bar. Pair both signs explicitly and avoid nested repeats.
- `(CDEF)` slurs consecutive sounding events. Include at least two. Only plain barlines may intervene. Rests and nested slurs are invalid (E207).
- `C4-C4` ties matching pitches. Place the hyphen immediately after the duration. Match letter, octave and accidental for every chord member. Across a plain barline, an unmarked destination inherits the tied alteration for that event alone. Ties may form chains.
- `(3CDE`, `(5` and `(7` start tuplets with factors 2/3, 4/5 and 4/7. Rests and chords each count as one event. The group closes automatically and must fit inside the bar (E203). An inner group occupies one outer slot. Factors multiply, so each inner sixteenth in `(3C(3D/E/F/G` lasts 1/36 of a whole note. Nest up to eight levels.

```stafftype
meter 2/4
unit 1/8

|: (3CDE F2 | G2-G2 :|
[CEG]2 z2 | C4 |]
```

The triplet fills one quarter note. F completes the first 2/4 bar.

From bar 2 onward, put `@meter("3/4")` or `@key("F")` before other prefixes in the first voice of the first part. Use each at most once per bar. The change applies to every voice until replaced. Written keys follow instrument transposition.

## 4. Expression and technique

Place directives before the event. Different signs can share an onset. A duplicate marking is an error even when written in two different forms.

| Long form | Short form | Effect |
|---|---|---|
| `@ppp @pp @p @mp @mf @f @ff @fff` | e.g. `!mp!` | Dynamic until the next change |
| `@sf`, `@fz` | `!sf!`, `!fz!` | Sforzato or forzato |
| `@cresc`, `@dim`, `@end` | `!<!`, `!>!`, `!end!` | Open or close a hairpin |
| `@finger("1,3,5")` | `!1,3,5!`, `!2-1!` | Fingers 0–5, hyphen for substitution |
| `@pedal`, `@repedal`, `@release` | `!Ped!`, `!Ped*!`, `!*!` | Depress, change or release pedal. Close it before the end (E209) |
| `@ottava("8va")`, `@loco` | `!8va!`, `!8vb!`, `!15ma!`, `!15mb!`, `!loco!` | Octave displacement and return |
| `@trill`, `@trillstart`, `@trillend` | `!tr!`, `!tr(!`, `!tr)!` | Trill or trill line boundaries |
| `@tremolo`, `@tremolo("3")` | `!/!`, `!//!`, `!///!` | One to three strokes, default two |
| `@arpeggio`, `@gliss` | `!arp!`, `!gliss!` | Arpeggiated chord or slide between single notes |
| `@cross`, `@cross("8")` | `!x!`, `!x8!` | Cross-staff beam over 2–64 attacks |
| `@chord("Dm7")` | `"Dm7"` | Chord symbol |
| `@lyric("se-")` | `w:` line | Lyric syllable |

A dynamic closes an active hairpin at its onset, before any new hairpin opens there. Do not overlap hairpins, close an inactive one or leave one open. For a swell within a note, use `@at("1/2","cresc") @at("1/1","end") A8`. Specify `cresc`, `dim` or `end` in time order at positive fractions up to 1 with power-of-two denominators.

Use `@text("Cantabile")` for anchored text. A single slashed grace note such as `@grace(B,)` consumes no metrical time and its accidental is local. Choose one upper sign among ornaments, fermata, bowing and extended articulations. See [signs](examples/studio-0700/segni.stf) and [ornaments](examples/ornamenti.stf) for `@trill`, `@turn` and `@mordent`. Tremolo strokes apply to quarter and half notes, including dotted forms. These signs add no timed events.

Technique markings affect one sounding event. A multiphonic label identifies a fingering chosen by the author. Write the pitches explicitly.

```stafftype
instrument tenor
@slap C2 @frullato D2 @subtone G,4 |
@multiphonic("M12") [CEG]4 z4 |]
```

## 5. Scores and transposition

```stafftype
title "Study in G minor"
pitch concert
key Gm
meter 4/4
unit 1/8
tempo 96

score {
  soprano  { @mf (GABc d2 c2) | B4 G4 |] }
  alto     { D2 G2 B2 G2      | G4 D4 |] }
  tenor    { B,2 D2 G2 D2     | D4 B,4 |] }
  baritone { G,,4 D,4         | G,,8 |] }
}
```

Parts appear from top to bottom in source order. Distinguish repeated instruments with unique identifiers, for example `alto first { … }` and `alto second { … }`. An omitted identifier defaults to the instrument name. Synchronize bars and barline types across parts.

| Instrument | Concert to written | Concert C4 | Concert G minor |
|---|---|---|---|
| `concert` | Unison | C4 | G minor |
| B♭ `soprano` | Up a major second | D4 | A minor |
| E♭ `alto` | Up a major sixth | A4 | E minor |
| B♭ `tenor` | Up a major ninth | D5 | A minor |
| E♭ `baritone` | Up a major thirteenth | A5 | E minor |
| B♭ `clarinet`, `trumpet` | Up a major second | D4 | A minor |
| F `horn` | Up a perfect fifth | G4 | D minor |
| `piccolo` | Down an octave | C3 | G minor |
| `contrabass` | Up an octave | C5 | G minor |

Written input uses the inverse interval to find sounding pitch. Stafftype resolves key signatures, accidentals and ties first, then transposes by diatonic and chromatic distance to preserve spelling.

### Clefs, voices and groups

Choose `treble`, `bass`, `alto` or `tenor` globally or locally after the part name. A local clef overrides the default (E303 for unknown clefs). The instrument `alto` is an alto saxophone.

```stafftype
pitch concert
score {
  group Strings {
    concert Violas clef alto { A2 B2 c4 |] & F4 E4 |] }
    concert Cellos clef bass { C,4 G,4 |] }
  }
}
```

After a voice's last barline, `&` starts the next voice at bar 1, including outside a score block. Each voice maintains separate accidentals, ties, slurs and directives. Match the meter and barlines across voices (E302). Voices 1 and 3 stem up, 2 and 4 down. A fifth voice triggers E305.

```stafftype
clef bass
C,2 G,2 @clef("tenor") D2 G2 | @clef("treble") c4 e4 |]
```

A clef change occupies no time and preserves pitch. Place it in voice 1 (E306). At the start of a later bar the new clef appears before the preceding barline. Each system restates the active clef at full size.

Use a named `group` for a bracket or `brace Piano { … }` for a brace. Include at least two consecutive staves (E304). Groups can nest up to 16 levels and may alternate with single parts. The outer group connects barlines across its staves.

## 6. Page layout and engraving

```stafftype
style {
  music-font: "Bravura"
  text-font: "Libertinus Serif"
  staff-size: 7mm
  staff-spacing: 9mm
  system-spacing: 20mm
  page: A4
  margin: 18mm
}

CDEF GABc | c8 |]
```

Use one property per line and set each property once. Measurements are positive. Staff size runs from the first line to the fifth. Staff and system spacing specify minimum clearances. The default staff spacing is 9 mm. Stafftype keeps at least nine staff spaces between the top lines of adjacent staves and increases clearance for collisions. The margin applies on all sides.

- **Fonts and profiles.** The public edition uses SMuFL glyph data derived from Bravura. Select `"Bravura"` or a bundled profile such as `"Stafftype Print"`. Other profiles include Screen, Historical and Vintage. Print and Vintage share settings here. Use `weight: light` or `weight: regular`. The `engraving: "Henle"` option controls slur geometry independently of font selection.
- **Systems.** Set `break-after: "5 11 17 23"` to end systems after specific bars. List positive, increasing bar numbers separated by spaces. Omit the final bar. Each page break in `page-after` must also occur in `break-after`.
- **Paper.** Use A3, A4, A5, B4, Letter or Legal, or set both `page-width` and `page-height`. The running `header` starts on page two and defaults to the part name in extracted parts. Use `footer` for footer text and `first-page` for numbering.
- **Parts.** Print, Screen and Historical reflow extracted single-staff parts. Set `part-breaks: score` to follow the conductor's score or `part-breaks: auto` to reflow. The score keeps its own layout. Use `part-size` to override staff size and `part-pitch: 25.3mm` for the preferred top-line distance between successive single-staff systems, subject to clearance.
- **Silence.** From system two, `hide-empty: on` hides empty staves while keeping braced pairs together. `multi-rests` combines consecutive rests. It defaults to `on` in parts and `off` in scores.

## 7. Formal grammar

Quoted literals are source characters. Commas concatenate, vertical bars separate alternatives, parentheses group, brackets mark optional elements and braces indicate zero or more occurrences. A semicolon ends each production.

The lexer prefers the longest valid token. Field and property lines end at `eol`. Keep pitches, chords, durations, fractions, directives, measurements and events from articulation through tie contiguous. Leave a space after an argument-free directive before a letter, as in `@p c`. Parentheses already delimit `@p(cdef)`. Compact fields expand before lexical analysis, preserving source locations.

### Document and style

```ebnf
document   = { field, eol }, [ style ], ( voices | score ) ;
field      = "title", string | "composer", string
           | "instrument", instrument | "pitch", ("written" | "concert")
           | "key", key | "meter", fraction | "unit", fraction
           | "tempo", integer | "clef", clef ;
key        = upper, [ "#" | "b" ], [ "m" ] ;
instrument = "concert" | "soprano" | "alto" | "tenor" | "baritone"
           | "clarinet" | "trumpet" | "horn" | "piccolo" | "contrabass" ;
clef       = "treble" | "bass" | "alto" | "tenor" ;
score      = "score", "{", ( part | group ), { part | group }, "}" ;
group      = ("group" | "brace"), identifier, "{", ( part | group ), { part | group }, "}" ;
part       = instrument, [ identifier ], [ "clef", clef ], "{", voices, "}" ;
voices     = music, [ "&", music, [ "&", music, [ "&", music ] ] ] ;
style      = "style", "{", eol, { property, eol }, "}" ;
property   = "part-breaks", ":", ("auto" | "score")
           | ("hide-empty" | "multi-rests"), ":", ("on" | "off")
           | "weight", ":", ("light" | "regular")
           | "first-page", ":", integer
           | "engraving", ":", quote, ("Henle" | "Standard"), quote
           | ("music-font" | "text-font" | "header" | "footer"
             | "break-after" | "page-after"), ":", string
           | ("staff-size" | "staff-spacing" | "system-spacing" | "margin"
             | "part-size" | "part-pitch" | "page-width" | "page-height"),
             ":", length
           | "page", ":", ("A3" | "A4" | "A5" | "B4" | "Letter" | "Legal") ;
length     = (integer | "0"), [ ".", digit, { digit } ], "mm" ;
```

### Music

```ebnf
music      = [ "|:" ], measure, { measure } ;
measure    = { change }, item, { item }, bar ;
change     = ("@meter" | "@key"), "(", string, ")" ;
bar        = "|]" | "||" | "|:" | ":|" | "|" ;
item       = { prefix }, event, [ ")" ] ;
prefix     = directive | sign | string | "(7" | "(5" | "(3" | "(" ;
event      = [ "." ], (note | chord), [ duration ], [ "-" ]
           | ("z" | "x"), [ duration ] ;
chord      = "[", note, note, { note }, "]" ;
note       = [ accidental ], (upper | lower), [ octave ] ;
accidental = "^^" | "__" | "^" | "_" | "=" ;
octave     = ",", { "," } | "'", { "'" } ;
upper      = "A" | "B" | "C" | "D" | "E" | "F" | "G" ;
lower      = "a" | "b" | "c" | "d" | "e" | "f" | "g" ;
duration   = integer, [ "/", integer ] | "/", [ integer ] ;
directive  = "@", (dynamic | "skip" | "cresc" | "dim" | "end"
           | "trill" | "turn" | "mordent" | "invertedturn" | "lowermordent"
           | "fermata" | "upbow" | "downbow" | "tenuto" | "accent" | "marcato" | "staccatissimo"
           | "grace", "(", note, ")" | "at", "(", string, ",", string, ")"
           | "slap" | "frullato" | "subtone" | "arpeggio" | "gliss"
           | "trillstart" | "trillend" | "pedal" | "repedal" | "release" | "loco"
           | ("tremolo" | "cross"), [ "(", string, ")" ]
           | ("text" | "multiphonic" | "clef" | "chord" | "lyric"
             | "finger" | "ottava"), "(", string, ")") ;
dynamic    = "sf" | "fz" | "ppp" | "pp" | "p" | "mp" | "mf" | "fff" | "ff" | "f" ;
sign       = "!", ( dynamic | "<" | ">" | "cresc" | "dim" | "end"
           | "Ped" | "Ped*" | "*" | "8va" | "8vb" | "15ma" | "15mb" | "loco"
           | "tr" | "tr(" | "tr)" | "/" | "//" | "///" | "arp" | "gliss"
           | "x", [ integer ] | finger ), "!" ;
finger     = fdigit, [ "-", fdigit ], { ",", fdigit, [ "-", fdigit ] } ;
fdigit     = "0" | "1" | "2" | "3" | "4" | "5" ;
```

A quoted prefix is a chord symbol. For directive arguments and shorthand signs see section 4. A repeated prefix or two simultaneous dynamics on one event is an error.

### Lexical elements

```ebnf
fraction   = integer, "/", integer ;
integer    = nonzero, { digit } ;
digit      = "0" | nonzero ;
nonzero    = "1" | "2" | "3" | "4" | "5" | "6" | "7" | "8" | "9" ;
identifier = letter, { letter | digit | "_" } ;
letter     = ? ASCII letter A–Z or a–z ? ;
string     = quote, { plain | escape }, quote ;
quote      = ? U+0022 ? ;
plain      = ? Unicode character except U+0022, U+005C, CR and LF ? ;
escape     = ? U+005C followed by U+0022 or U+005C ? ;
eol        = ? LF after optional whitespace and comment ? ;
```

### Compact notation

Compact fields are recognized on the first nonblank, noncomment line. See the compact notation section for staff and verse rules.

```ebnf
compact    = { header }, ( musicline, { musicline }
                         | staff, { staff | musicline } ) ;
header     = ("T" | "C"), ":", text, eol
           | "M", ":", fraction, eol | "L", ":", fraction, eol
           | "K", ":", key, eol | "Q", ":", integer, eol
           | "S", ":", property, eol | "P", ":", identifier, eol ;
staff      = "V", ":", identifier, { option }, eol ;
option     = clef | instrument | "clef=", clef | "instrument=", instrument ;
musicline  = line, eol, [ lyrics ] ;
lyrics     = verse, eol, { verse, eol } ;
verse      = "w:", syllable, { syllable } ;
syllable   = "*" | ? up to 128 bytes without whitespace, optionally ending in - or _ ? ;
line       = ? line that does not start with a field ? ;
text       = ? rest of line ? ;
```


## 8. Validation and diagnostics

1. Major and minor keys allow up to seven sharps or flats. Meter and unit denominators must be powers of two. Use 1 as the unit numerator and a positive integer tempo.
2. Each bar must fill its meter, including the first and last. Stafftype distinguishes 6/8 from 3/4 even though their durations match.
3. Check tuplets before bar totals. An incomplete triplet can explain the missing time. Check repeat pairs, ties, slurs and hairpins before comparing parts.
4. Diagnostics may include one-based line, column, part, bar and a suggested fix. An incomplete bar points to its closing barline. Messages may appear in Italian. For `CDEF GAB |`, E201 means the bar contains 7/8 and needs one more eighth note.

### Minimal test cases

Each row is a separate document with default settings.

| Source | Expected result |
|---|---|
| `CDEF GABc \|]` | 8 events, 2 beams, 1 bar |
| `C3/2D/ E2 [CEG]2 z2 \|]` | 5 events totaling a whole note |
| `(3CDE (3FGA B2 c2 \|]` | 2 triplets totaling a whole note |
| `^F8- \| F4 F4 \|]` | F sharp tied across the bar, then F natural |
| `C/0 D8 \|]` | E101 · Invalid divisor |
| `[C2EG]8 \|]` | E102 · Duration inside chord |
| `CDEF GAB \|` | E201 · Missing eighth |
| `C8 z \|` | E202 · Extra eighth |
| `(3CD \|` | E203 · Incomplete triplet |
| `C4-D4 \|]` | E204 · Tie between different pitches |
| `@cresc C8 \|]` | E205 · Unclosed hairpin |
| `C8 :\|` | E206 · Missing repeat start |

## 9. Limits in version 1.0

The parser tracks source locations, exact onset times, durations and beam grouping. Unknown constructs produce errors. The following cases fall outside the grammar.

- Pickups and incomplete bars
- Tuplets other than 3, 5 and 7 or tuplets spanning barlines
- Alternate endings
- Groups of grace notes
- Microtones and accidentals beyond double sharps and flats
- Chord diagrams and tablature
- Mixed rhythms or multiple voices per hand in cross-staff beams
- Direct import of ABC files
