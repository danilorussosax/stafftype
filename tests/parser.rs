use stafftype::{parse, Time};

#[test]
fn default_and_explicit_settings() {
    let d = parse("C8 |]").unwrap();
    assert_eq!((d.meter, d.unit, d.tempo), (Time(4,4), Time(1,8), 120));
    assert_eq!(d.style["music-font"], "Bravura");
    let d = parse("meter 6/8\nunit 1/16\nstyle {\nmargin: 0.5mm\npage: A3\n}\nC12 |]").unwrap();
    assert_eq!(d.meter, Time(6,8));
    assert_eq!(d.parts[0].measures[0].events[0].duration, Time(3,4));
    assert_eq!(d.style["margin"], "0.5mm");
    assert_eq!(d.style["page"], "A3");
}

#[test]
fn key_signatures_major_and_minor() {
    for (major, minor, count) in [
        ("Cb", "Abm", -7), ("Gb", "Ebm", -6), ("Db", "Bbm", -5),
        ("Ab", "Fm", -4), ("Eb", "Cm", -3), ("Bb", "Gm", -2),
        ("F", "Dm", -1), ("C", "Am", 0), ("G", "Em", 1),
        ("D", "Bm", 2), ("A", "F#m", 3), ("E", "C#m", 4),
        ("B", "G#m", 5), ("F#", "D#m", 6), ("C#", "A#m", 7),
    ] {
        for key in [major, minor] {
            let d = parse(&format!("key {key}\n[DEFGABC]8 |]")).unwrap();
            let pitches = &d.parts[0].measures[0].events[0].written;
            assert_eq!(d.fifths, count, "{key}");
            assert_eq!(pitches.iter().map(|p| p.alter).sum::<i32>(), count);
        }
    }
}

#[test]
fn triplet_with_chord_and_rest() {
    let d = parse("(3[CE]zG A6 |]").unwrap();
    let events = &d.parts[0].measures[0].events;
    for (i, event) in events[..3].iter().enumerate() {
        assert_eq!(event.triplet, i as u8 + 1);
        assert_eq!(event.duration, Time(1,12));
        assert!(!event.beam_previous);
    }
    assert_eq!(events[3].start, Time(1,4));
}

#[test]
fn tied_chord_with_reordered_notes() {
    let d = parse("[^CE]8- | [EC]4 [EC]4 |]").unwrap();
    let events = &d.parts[0].measures[1].events;
    assert_eq!(events[0].written[1].alter, 1);
    assert_eq!(events[1].written[1].alter, 0);
    assert_eq!(parse("[^CE]8- | [E=C]8 |]").unwrap_err().code, "E204");
}

#[test]
fn repeats_directives_and_slurs() {
    let d = parse("|: @p @cresc (.C.D E6 | F4) @f @dim G2 @end A2 :|").unwrap();
    let p = &d.parts[0];
    assert!(p.initial_repeat);
    let first = &p.measures[0].events;
    assert!(first[0].slur_start && first[0].staccato && first[1].beam_previous);
    assert_eq!(first[0].directives[1].name, "cresc");
    assert!(p.measures[1].events[0].slur_end);
    assert_eq!(p.measures[1].events[0].start, Time(1,1));
    assert_eq!(p.measures[1].bar, ":|");
}

#[test]
fn independent_part_state() {
    let d = parse("pitch concert\nscore { alto a { ^F4 F4 | } alto b { F8 | } }").unwrap();
    assert_eq!(d.parts[0].measures[0].events[1].sounding[0].alter, 1);
    assert_eq!(d.parts[1].measures[0].events[0].sounding[0].alter, 0);
    let e = parse("pitch concert\nscore { alto a { C8 | C8 | } tenor b { C8 | D7 | } }").unwrap_err();
    assert_eq!((e.code, e.part.as_deref(), e.measure), ("E201", Some("b"), 2));
}

#[test]
fn mismatched_parts() {
    for s in ["C8 |]", "C8 | D8 |", "|: C8 :|"] {
        let src = format!("pitch concert\nscore {{ alto {{ C8 | }} tenor {{ {s} }} }}");
        assert_eq!(parse(&src).unwrap_err().code, "E302");
    }
}

#[test]
fn malformed_tokens_and_structure() {
    for s in [
        "", "% comment", "C8 |] ☃", "C8 |] |", "C8 |: D8 |]", "@pC8 |]",
        "C8 - | C8 |]", "C,'8 |]", "C/ 2 |]", "@text( \"a\") C8 |]",
        "C8 |] % comment\nD8 |]", "C8 || :|", "C8 |: |: C8 :|",
        "C8 |] }", "style {\npage: Letter\npage: A3\n}\nC8 |]",
        "style {\nmargin: 0.0mm\n}\nC8 |]", "unit 1/3\nC8 |]",
        "pitch concert\nscore { alto { C8 | } tenor { C8 | }",
        "key G\nkey C\nC8 |]", "tempo 4294967296\nC8 |]",
        "C4294967296 |]", "C/4294967291D/4294967279E/4294967231F/4294967197G/4294967189 |]",
    ] {
        assert!(parse(s).is_err(), "accepted {s:?}");
    }
}

#[test]
fn every_example_prefix_is_safe_to_parse() {
    // During editing, any character boundary can temporarily be the end of input.
    for source in [
        include_str!("../examples/legato.stf"),
        include_str!("../examples/quartetto.stf"),
        include_str!("../examples/ritornello.stf"),
        include_str!("../examples/scala.stf"),
        include_str!("../examples/stile.stf"),
        include_str!("../examples/tecniche.stf"),
    ] {
        for (end, _) in source.char_indices() {
            if let Err(e) = parse(&source[..end]) {
                assert!(e.pos.byte <= end && source.is_char_boundary(e.pos.byte));
                assert!(e.pos.line > 0 && e.pos.column > 0);
            }
        }
    }
}
