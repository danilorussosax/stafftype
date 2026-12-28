use stafftype::{parse,svg,Time};
const PIANO:&str=include_str!("../examples/edizione-1000/Passaggi.stf");
const VOICE:&str=include_str!("../examples/edizione-1000/Strofe.stf");
const GROUPS:&str=include_str!("../examples/edizione-1000/Gruppi.stf");

#[test]
fn shared_beams_and_player_boundaries() {
    let d=parse(PIANO).unwrap();
    assert_eq!(d.player_ids(),["Piano"]);
    for id in ["MD","MS"] {
        let single=d.extract(id).unwrap();
        assert!(!svg::render(&single).unwrap().contains("cross-staff-beam"));
    }
    let both=svg::render(&d.extract("Piano").unwrap()).unwrap();
    assert_eq!(both.matches("cross-staff-beam").count(),7);
    assert_eq!(both.matches("class=\"event\"").count(),32);
    let s="pitch concert\nscore { group Tutti { concert Fl {C8 |] } brace Keys { concert R {!x!xxCE G4 |] } concert L clef bass {C,G,xx z4 |] } } } }";
    let orch=parse(s).unwrap();
    assert_eq!(orch.player_ids(),["Fl","Keys"]);
    assert!(svg::render(&orch.extract("Keys").unwrap()).unwrap().contains("cross-staff-beam"));
}

#[test]
fn shared_sixteenths() {
    let s="P: Duo\nL: 1/16\nV: MD\n!x!xxCE z12 |]\nV: MS bass\nC,G,xx z12 |]";
    let d=parse(&s.replace("z12","z8 z4")).unwrap();
    assert!(svg::render(&d).unwrap().contains("cross-staff-beam"));
}

#[test]
fn reject_invalid_shared_stems() {
    for s in [PIANO.replace("xxCE ","xCCE "),PIANO.replace("!x8!","!x90!"),PIANO.replace("P: Piano",""),
              PIANO.replace("xxCEGECC","xxCE!x!GECC"),PIANO.replace("C,G,xx ","C,2xx ")] {
        assert_eq!(parse(&s).unwrap_err().code,"E210");
    }
}
#[test]
fn exact_nested_time_and_engraving() {
    let d=parse(GROUPS).unwrap();
    let m=&d.parts[0].measures;
    assert_eq!(m[0].events[1].duration,Time(1,36));
    assert_eq!(m[0].events[5].start,Time(1,4));
    assert_eq!(m[1].events[1].duration,Time(1,60));
    assert_eq!(m[1].events[7].start,Time(5,4));
    let s=svg::render(&d).unwrap();
    assert_eq!(s.matches("nested-tuplet").count(),10);
    for broken in ["(3C(3DEF |]", "(3(3(3(3(3(3(3(3(3ABC |]"] {
        assert_eq!(parse(broken).unwrap_err().code,"E203");
    }
}

#[test]
fn verses_survive_system_breaks() {
    let doc=parse(VOICE).unwrap();
    let systems=svg::systems(&doc).unwrap();
    assert_eq!(systems.len(),2);
    for s in systems {
        assert_eq!(s.matches("class=\"lyric\"").count(),1);
        assert_eq!(s.matches("class=\"lyric2\"").count(),1);
    }
    let src="K: C\nC8 |]\nw: la\nw: ri\nw: tre";
    assert!(svg::render(&parse(src).unwrap()).unwrap().contains("lyric3"));
    assert_eq!(parse(&(src.to_owned()+"\nw: extra word")).unwrap_err().code,"E111");
    assert_eq!(parse(&("K: C\nC8 |]\n".to_owned()+&"w: la\n".repeat(17))).unwrap_err().code,"E111");
}

#[test]
fn vector_weights_preserve_time_and_change_ink() {
    let source=include_str!("../examples/edizione-1000/Peso.stf");
    let light=parse(source).unwrap();
    let regular=parse(&source.replace("light","regular")).unwrap();
    assert!(parse(&source.replace("light","unknown")).is_err());
    let a=svg::render(&light).unwrap();
    let b=svg::render(&regular).unwrap();
    assert!(a.contains("stroke-width=\"0.08\""));
    assert!(b.contains("stroke-width=\"0.12\""));
    for (l,r) in light.parts[0].measures.iter().zip(&regular.parts[0].measures) {
        for (x,y) in l.events.iter().zip(&r.events) {
            assert_eq!(x.duration,y.duration);
            assert_eq!(x.written,y.written);
        }
    }
}

#[test]
fn part_pitch_respects_clearance_and_leaves_full_score_alone() {
    let source=include_str!("../examples/edizione-1000/Peso.stf");
    let pages=|src:&str,pitch:&str| {
        let doc=parse(&format!("S: part-pitch: {pitch}mm\n{src}")).unwrap();
        svg::pages(&doc).unwrap()
    };
    assert_ne!(pages(source,"25.3"),pages(source,"35.0"));
    assert_eq!(pages(source,"1"),pages(source,"2"));
    assert_eq!(pages(PIANO,"25.3"),pages(PIANO,"35.0"));
    assert!(parse("S: part-pitch: 0mm\nK: C\nC8 |]").is_err());
}
