use stafftype::{parse,svg,Time,Voice};
const SUITE:&str=include_str!("../examples/correnti.stf");
#[test]
fn page_breaks_preserve_complete_systems() {
    let d=parse(SUITE).unwrap();
    let pages=svg::pages(&d).unwrap();
    assert_eq!(pages.len(),2);
    assert!(pages[0].contains("data-end=\"18\""));
    assert!(pages[1].contains("data-end=\"36\""));
    for p in &pages {
        assert!(p.contains("width=\"210.000mm\" height=\"297.000mm\""));
        assert_eq!(p.matches("class=\"system\"").count(),3);
        assert_eq!(p.matches("class=\"measure\"").count(),72);
    }
    let systems=svg::systems(&d).unwrap();
    assert_eq!(systems.len(),6);
    assert_eq!(systems.concat().matches("class=\"event\"").count(),410);
}

#[test]
fn page_formats_and_oversize() {
    for (paper,h) in [("Letter","279.400"),("A3","420.000")] {
        let d=parse(&format!("style {{\n page: {paper}\n}}\nC8 |]")).unwrap();
        assert!(svg::pages(&d).unwrap()[0].contains(&format!("height=\"{h}mm\"")));
    }
    let p=svg::pages(&parse(include_str!("../examples/tutti.stf")).unwrap()).unwrap();
    assert!(p[0].contains("scale(0."));
    assert_eq!(p[0].matches("class=\"staff\"").count(),16);
}

#[test]
fn parts_follow_global_changes() {
    let d=parse(SUITE).unwrap();
    let c=d.extract("Clarinetto").unwrap();
    assert_eq!(c.parts.len(),1);
    let m=&c.parts[0].measures;
    assert_eq!((m[6].meter,m[6].fifths),(Time(3,4),1));
    assert_eq!((m[12].meter,m[12].fifths),(Time(6,8),4));
    assert_eq!(m[18].fifths,2);
    assert_eq!(d.parts[2].measures[12].fifths,3);
    assert_eq!(m[0].events[0].written[0].step,5);
    assert_eq!(d.extract("Fiati").unwrap().parts.len(),4);
    assert!(d.extract("Flauti").is_err());
}
#[test]
fn reduction_preserves_sounding_pitches() {
    let d=parse(SUITE).unwrap().reduction().unwrap();
    assert_eq!(d.staff_end(0),2);
    assert_eq!(d.parts[2].voice,Voice::Upper);
    for p in &d.parts {
        assert_eq!(p.measures[12].fifths,2);
        for e in p.measures.iter().flat_map(|m|&m.events) { assert_eq!(e.written,e.sounding); }
    }
    let big=parse(include_str!("../examples/tutti.stf")).unwrap();
    assert!(big.reduction().is_err());
    assert_eq!(big.extract("Corni").unwrap().parts.len(),4);
    assert_eq!(big.extract("Piano").unwrap().groups[0].depth,0);
}

#[test]
fn ratios_and_glyphs() {
    let d=parse(include_str!("../examples/ornamenti.stf")).unwrap();
    let m=&d.parts[0].measures;
    assert_eq!(m[0].events[1].duration,Time(1,10));
    assert_eq!(m[2].events[1].duration,Time(1,14));
    let out=svg::render(&d).unwrap();
    for code in ["E885","E887","E566","E567","E56C","E261"] {
        assert!(out.contains(&format!("href=\"#g{code}\"")));
    }
    for s in ["(5CDEF |]","@trill z8 |]","@tremolo C8 |]","C8 | @meter(\"3/5\") C8 |]"] {
        assert!(parse(s).is_err(),"{s}");
    }
}

#[test]
fn mixed_rhythms_keep_septuplet_even() {
    let svg=svg::render(&parse(SUITE).unwrap()).unwrap();
    let bar=svg.split_once("data-number=\"10\"").unwrap().1.split("class=\"measure\"").next().unwrap();
    let xs:Vec<f64>=bar.split("data-x=\"").skip(1).map(|s|s.split_once('"').unwrap().0.parse().unwrap()).collect();
    for w in xs[..7].windows(2) {assert!((1.45..2.2).contains(&(w[1]-w[0])));}
}

#[test]
fn typst_example_preserves_literal_input() {
    let source = "title \"#example\"\nC8 |]";
    let module = stafftype::pdf::example(source).unwrap();
    assert!(module.ends_with(r##"#let source = "title \"#example\"\nC8 |]"
"##));
    assert!(stafftype::pdf::example("C |]").is_err());
}
