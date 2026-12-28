use stafftype::{parse, svg};

const PIANO: &str = include_str!("../examples/notation-0920/piano.stf");
const VOCE: &str = include_str!("../examples/notation-0920/voce.stf");

#[test]
fn piano_score_and_separate_hands() {
    let doc=parse(PIANO).unwrap();
    let pages=svg::pages(&doc).unwrap();
    assert_eq!(pages.len(),1);
    let right=svg::render(&doc.extract("MD").unwrap()).unwrap();
    let left=svg::render(&doc.extract("MS").unwrap()).unwrap();
    for class in ["arpeggio","fingering","glissando","trill-line","ottava","pedal"] {
        let marker=format!(r#"class="{class}""#);
        assert!(pages[0].contains(&marker),"{class}");
        assert_eq!(right.contains(&marker),class!="pedal");
        assert_eq!(left.contains(&marker),matches!(class,"pedal"|"ottava"));
    }
    assert!(left.contains(r#"data-shift="8vb""#));
    assert!(!pages[0].contains("NaN"));
}

#[test]
fn syllables_and_chords_are_escaped_and_continued() {
    let doc=parse(&VOCE.replace("Dm7","A&B")).unwrap();
    let systems=svg::systems(&doc).unwrap();
    assert_eq!(systems.len(),2);
    assert!(systems[0].contains("A&amp;B"));
    for s in &systems {
        assert!(s.contains(r#"class="lyric""#));
        assert!(s.contains(r#"class="chord""#));
        assert!(s.contains(r#"stroke-width="0.1""#));
    }
    assert!(systems[1].contains(r#"stroke-width="0.095""#));
}

#[test]
fn octave_lines_preserve_input_pitch_and_stop_before_loco() {
    for mode in ["written","concert"] {
        for (symbol,shift) in [("8va",1),("8vb",-1),("15ma",2),("15mb",-2)] {
            let doc=parse(&format!("pitch {mode}\n@ottava(\"{symbol}\") C4 @loco C4 |]")).unwrap();
            let e=&doc.parts[0].measures[0].events;
            assert_eq!(e[0].written[0].octave,if mode=="written"{4}else{4-shift});
            assert_eq!(e[0].sounding[0].octave,if mode=="concert"{4}else{4+shift});
            assert_eq!(e[1].written[0],e[1].sounding[0]);
            assert_eq!(e[1].written[0].octave,4);
        }
    }
}

#[test]
fn tremolo_stroke_count_and_legacy_default() {
    for (arg,n) in [("",2),("(\"1\")",1),("(\"2\")",2),("(\"3\")",3)] {
        let s=svg::render(&parse(&format!("@tremolo{arg} C4 D4 |]")).unwrap()).unwrap();
        assert_eq!(s.matches(r#"stroke-width="0.37""#).count(),n);
    }
}

#[test]
fn multiple_simultaneous_spans_across_silent_system() {
    let d=parse(r#"style {
 break-after: "1 3"
 multi-rests: on
}
@pedal @ottava("8va") @trillstart C8 | z8 | z8 | @trillend @release @loco D8 |]"#).unwrap();
    let systems=svg::systems(&d).unwrap();
    assert_eq!(systems.len(),3);
    for s in systems {
        assert!(!s.contains(r#"class="multi-rest""#));
        for class in ["pedal","trill-line","ottava"] {
            assert!(s.contains(&format!(r#"class="{class}""#)),"{class}");
        }
    }
}

#[test]
fn glissando_continues_to_an_accidental_on_the_next_system() {
    let d=parse("style {\n break-after: \"1\"\n}\n@gliss C8 | ^d8 |]").unwrap();
    let systems=svg::systems(&d).unwrap();
    assert_eq!(systems.len(),2);
    assert!(systems.iter().all(|s|s.contains(r#"class="glissando""#)));
}

#[test]
fn reject_invalid_intervals_arguments_and_targets() {
    for music in [
        "@pedal C8", "@release C8", "@repedal C8", "@pedal C4 @pedal D4",
        "@trillstart C8", "@trillend C8", "@ottava(\"8va\") C8", "@loco C8",
        "@ottava(\"8\") C4 @loco D4", "@ottava(\"8va\") C4- @loco C4",
        "@gliss C8", "@gliss C4 z4", "@gliss [CE]4 G4", "@gliss G4 [CE]4",
        "@arpeggio C8", "@tremolo(\"4\") C4 D4", "@tremolo C8",
        "@finger(\"6\") C8", "@finger(\"1,2\") C8", "@finger(\"1-2-3\") C8",
        "@lyric(\"-\") C8", "@lyric(\"lu\") z8", "@chord(\" \") C8",
    ] {
        let err=parse(&format!("{music} |]")).unwrap_err();
        assert!(matches!(err.code,"E207"|"E209"),"{music} {err}");
    }
}
