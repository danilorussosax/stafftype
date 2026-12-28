use stafftype::{parse, svg::render, Clef, Voice};

#[test]
fn shared_clef_under_sustained_notes() {
    let d=parse(r#"G2 @clef("bass") C2 D4 | E8 |] & G4 C4 | E8 |]"#).unwrap();
    let lower=&d.parts[1].measures;
    assert_eq!(lower[0].events[0].clef,Clef::Treble);
    assert_eq!(lower[0].events[1].clef,Clef::Bass);
    assert_eq!(lower[1].events[0].clef,Clef::Bass);
    let svg=render(&d).unwrap();
    assert_eq!(svg.matches("class=\"clef-change\"").count(),1);
    assert_eq!(d.parts[0].measures[0].events[1].written,lower[0].events[1].written);
}

#[test]
fn clef_before_bar_and_redundant_change() {
    let d=parse(r#"C8 | @clef("bass") C4 @clef("bass") C4 |]"#).unwrap();
    let svg=render(&d).unwrap();
    let (a,b)=svg.split_once("data-number=\"2\"").unwrap();
    assert_eq!(a.matches("class=\"clef-change\"").count(),1);
    assert!(!b.contains("class=\"clef-change\""));
}

#[test]
fn new_system_carries_clef() {
    let src=format!("C8 | @clef(\"bass\") C8 | {} C8 |]", "CDEG FEDC | ".repeat(12));
    let svg=render(&parse(&src).unwrap()).unwrap();
    let systems:Vec<_>=svg.split("class=\"staff\"").skip(1).collect();
    assert!(systems.len()>1);
    for staff in &systems[1..] {
        assert!(staff.split("class=\"voice\"").next().unwrap().contains("#gE062"));
    }
}

#[test]
fn invalid_local_changes() {
    for (s,code) in [(r#"@clef("guitar") E8 |]"#,"E303"),
                     (r#"G8 |] & @clef("bass") C8 |]"#,"E306")] {
        assert_eq!(parse(s).unwrap_err().code,code);
    }
}

#[test]
fn one_staff_four_streams() {
    let d=parse(include_str!("../examples/quattro.stf")).unwrap();
    assert_eq!(d.parts.iter().map(|p|p.voice).collect::<Vec<_>>(),
        [Voice::Upper,Voice::Lower,Voice::Third,Voice::Fourth]);
    let svg=render(&d).unwrap();
    assert_eq!(svg.matches("class=\"staff\"").count(),1);
    assert_eq!(svg.matches("class=\"voice\"").count(),4);
    assert_eq!(svg.matches("class=\"measure\"").count(),16);
    assert_eq!(d.staff_end(0),4);
}

#[test]
fn three_streams_then_a_single_staff() {
    let d=parse("pitch concert\nscore { concert X { c8 |] & C8 |] & G8 |] } concert Y { C8 |] } }").unwrap();
    assert_eq!(d.staff_end(0),3);
    assert_eq!(d.staff_end(3),4);
    assert_eq!(render(&d).unwrap().matches("class=\"staff\"").count(),2);
}

#[test]
fn nested_braces_do_not_share_a_lane() {
    let d=parse("pitch concert\nscore { brace A { brace B { concert X { C8 |] } concert Y { E8 |] } } concert Z { G8 |] } } }").unwrap();
    assert_eq!((d.groups[0].end,d.groups[1].end),(3,2));
    let svg=render(&d).unwrap();
    let xs:Vec<f64>=svg.split("class=\"brace\" transform=\"translate(").skip(1)
        .map(|s|s.split_once(' ').unwrap().0.parse().unwrap()).collect();
    assert_eq!(xs.len(),2);
    assert!(xs[1]-xs[0]>1.8);
}

#[test]
fn tutti_preserves_all_34_heads() {
    let d=parse(include_str!("../examples/tutti.stf")).unwrap();
    assert_eq!(d.parts.len(),19);
    let pitches:usize=d.parts.iter().map(|p|p.measures[1].events[0].written.len()).sum();
    assert_eq!(pitches,34);
    let svg=render(&d).unwrap();
    assert_eq!(svg.matches("class=\"staff\"").count(),16);
    assert_eq!(svg.matches("class=\"brace\"").count(),1);
    assert_eq!(svg.matches("href=\"#gE0A2\"").count(),35); // plus the opening tuba whole note
}

#[test]
fn four_voices_and_competing_signs() {
    let d=parse("^c4 d4 |] & _B4 A4 |] & ^d4 e4 |] & _A4 G4 |]").unwrap();
    let svg=render(&d).unwrap();
    let mut xs:Vec<f64>=["E260","E262"].iter().flat_map(|code| {
        let marker=format!("#g{code}\" transform=\"translate(");
        svg.split(&marker).skip(1).map(|s|s.split_once(' ').unwrap().0.parse::<f64>().unwrap()).collect::<Vec<_>>()
    }).collect();
    xs.sort_by(f64::total_cmp);
    assert_eq!(xs.len(),4);
    assert!(xs.windows(2).all(|pair|pair[1]-pair[0]>0.9));
}

#[test]
fn tie_ends_at_new_staff_position() {
    let svg=render(&parse(r#"C4- @clef("bass") C4 |]"#).unwrap()).unwrap();
    let path=svg.split_once("class=\"tie\"").unwrap().1.split_once(" d=\"M").unwrap().1;
    let (a,b)=path.split_once('C').unwrap();
    let start:f64=a.split_whitespace().last().unwrap().parse().unwrap();
    let end:f64=b.split_once('L').unwrap().0.split_whitespace().last().unwrap().parse().unwrap();
    assert!((start-end-6.).abs()<0.5);
}
