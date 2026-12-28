use stafftype::{parse,svg};
use std::process::Command;

const DUO:&str=include_str!("../examples/edizione-0920/Duetto.stf");
const TRIO:&str=include_str!("../examples/edizione-0920/Parti.stf");
#[test]
fn shorthand_preserves_music_and_source() {
    let source="% studio\r\nT: Città\r\nM: 4/4\r\nK: G\r\nG2 A2 B2 c2 | B4 G4 |]";
    let d=parse(source).unwrap();
    let long=parse("title \"Città\"\nmeter 4/4\nkey G\nG2 A2 B2 c2 | B4 G4 |]").unwrap();
    let e=&d.parts[0].measures[1].events[0];
    assert_eq!((e.pos.line,e.pos.column,e.pos.byte),(5,15,source.find("B4").unwrap()));
    let mut normalized=d.clone();
    for (a,b) in normalized.parts[0].measures.iter_mut().zip(&long.parts[0].measures) {
        for (u,v) in a.events.iter_mut().zip(&b.events) {u.pos=v.pos;}
    }
    assert_eq!(svg::render(&long).unwrap(),svg::render(&normalized).unwrap());
}
#[test]
fn diagnostics_follow_interleaved_voices() {
    let src="K: C\nV: Fl\nC8 |\nV: Ob\nD8 | E8 |]\nV: Fl\n  ?8 |]";
    let err=parse(src).unwrap_err();
    assert_eq!((err.pos.line,err.pos.column,err.pos.byte),(7,3,src.find('?').unwrap()));
    for s in ["V: A clef=unknown","V: A mode=foo","V: A instrument=nope","V: A clef=bass\nV: A clef=alto","V: ../name"] {
        assert!(parse(s).is_err());
    }
}
#[test]
fn cuts_keep_the_complete_opening() {
    let d=parse(TRIO).unwrap();
    assert_eq!(d.paper_mm(),(148.,210.));
    let pages=svg::pages(&d).unwrap();
    assert_eq!(pages.len(),2);
    assert!(pages[0].contains("data-end=\"12\""));
    assert_eq!(pages[0].matches("class=\"staff\" data-part=\"Flauto\"").count(),2);
    assert_eq!(pages[1].matches("class=\"staff\" data-part=\"Clarinetto\"").count(),1);
    assert_eq!(d.parts[0].measures.len(),24);
}
#[test]
fn part_reflows_without_losing_events() {
    let part=parse(TRIO).unwrap().extract("Clarinetto").unwrap();
    assert!(!part.style.contains_key("page-after"));
    assert_eq!(part.parts[0].measures.len(),24);
    let s=svg::render(&part).unwrap();
    for n in [4,8] {assert!(s.contains(&format!("class=\"multi-rest\" data-count=\"{n}\"")));}
    let fixed=parse(&TRIO.replace("S: hide-empty: on","S: part-breaks: score")).unwrap().extract("Clarinetto").unwrap();
    assert_eq!(svg::pages(&fixed).unwrap().len(),2);
    assert!(!svg::render(&fixed).unwrap().contains("data-count=\"8\""));
}
#[test]
fn custom_paper_and_forced_page() {
    let d=parse(&format!("S: page-width: 180mm\nS: page-height: 250mm\nS: page-after: \"1\"\n{DUO}")).unwrap();
    assert_eq!(d.paper_mm(),(180.,250.));
    assert_eq!(svg::pages(&d).unwrap().len(),2);
    assert_eq!(d.extract("Violoncello").unwrap().parts.len(),1);
}
#[test]
fn batch_export_never_replaces_files() {
    let dir=std::env::temp_dir().join(format!("stafftype-batch-{}",std::process::id()));
    let run=||Command::new(env!("CARGO_BIN_EXE_stafftype")).arg("--parts-dir").arg(&dir)
        .arg("examples/edizione-0920/Duetto.stf").output().unwrap();
    if Command::new("typst").arg("--version").output().is_err(){return;}
    let first=run();
    assert!(first.status.success(),"{}",String::from_utf8_lossy(&first.stderr));
    for f in ["01-Violino.pdf","02-Violoncello.pdf"] {
        assert!(std::fs::read(dir.join(f)).unwrap().starts_with(b"%PDF"));
    }
    assert!(!run().status.success());
    std::fs::remove_dir_all(dir).unwrap();
}

#[test]
fn silent_bar_is_centred_when_another_staff_subdivides() {
    let source="M: 4/4\nV: Fl\nCDEF GABc | CDEF GABc |]\nV: Ob\nz8 | z8 |]";
    let d=parse(source).unwrap();
    let svg=svg::render(&d).unwrap();
    let attack=|name:&str|->f64 {
        svg.split_once(&format!("class=\"voice\" data-part=\"{name}\"")).unwrap().1
            .split_once("data-number=\"2\"").unwrap().1.split_once("data-x=\"").unwrap().1
            .split('"').next().unwrap().parse().unwrap()
    };
    assert!(attack("Ob")-attack("Fl")>5.);
}

#[test]
fn multi_rests_respect_double_bars_and_instructions() {
    let source="S: multi-rests: on\nz8 | z8 || z8 | @p z8 | z8 | z8 |]";
    let svg=svg::render(&parse(source).unwrap()).unwrap();
    assert_eq!(svg.matches("data-count=\"2\"").count(),2);
    assert!(svg.contains("data-number=\"4\""));
}

#[test]
fn headers_report_the_original_field() {
    let source="T: È sera\nM: xx\nK: G\nG8 |]";
    let err=parse(source).unwrap_err();
    assert_eq!((err.pos.line,err.pos.column,err.pos.byte),(2,1,source.find("M:").unwrap()));
}
