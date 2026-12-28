use stafftype::{parse, svg};

fn same(long: &str, short: &str) {
    let a = parse(long).unwrap();
    let mut b = parse(short).unwrap();
    assert_eq!(a.parts.len(), b.parts.len());
    for (p, q) in a.parts.iter().zip(&mut b.parts) {
        assert_eq!(p.measures.len(), q.measures.len());
        for (m, n) in p.measures.iter().zip(&mut q.measures) {
            assert_eq!(m.events.len(), n.events.len());
            for (e, f) in m.events.iter().zip(&mut n.events) {
                f.pos = e.pos;
                assert_eq!(e, &*f);
            }
        }
    }
    assert!(svg::pages(&a).unwrap() == svg::pages(&b).unwrap());
}

#[test]
fn proofs_match_long_form() {
    same(include_str!("../examples/notation-0920/piano.stf"),include_str!("../examples/edizione-0950/piano.stf"));
    same(include_str!("../examples/notation-0920/voce.stf"),include_str!("../examples/edizione-0950/voce.stf"));
    same(include_str!("../examples/edizione-0920/Parti.stf"),include_str!("../examples/edizione-0950/Parti.stf"));
    same(include_str!("../examples/edizione-0920/Duetto.stf"),include_str!("../examples/edizione-0950/Duetto.stf"));
}

#[test]
fn dynamics_and_octaves() {
    for name in ["ppp","pp","p","mp","mf","f","ff","fff","sf","fz"] {
        same(&format!("@{name} @cresc C4 @end D4 |]"), &format!("!{name}!!<!C4 !end!D4 |]"));
    }
    for sign in ["8va","8vb","15ma","15mb"] {
        same(&format!("@ottava(\"{sign}\") C4 @loco D4 |]"), &format!("!{sign}!C4 !loco!D4 |]"));
    }
}

#[test]
fn invalid_shortcuts_are_rejected() {
    for source in ["!!C8 |","!p C8 |","!p!@p C8 |","!6!C8 |","!3,4!C8 |","!3!@finger(\"2\") C8 |",
                   "!arp!C8 |","!Ped!C8 |","!8va!C8 |","!>!C8 |","!*!C8 |","!tr(!C8 |",
                   "V: Sax alto\nC8 |","V: Sax tenor\nC8 |","!☀!C8 |","!p\n!C8 |"] {
        assert!(parse(source).is_err(),"{source}");
    }
}

#[test]
fn errors_use_original_coordinates() {
    let s="T: È sera\r\nV: Fl\r\n  !inesistente!C8 |]";
    let pos=parse(s).unwrap_err().pos;
    assert_eq!((pos.line,pos.column,pos.byte),(3,3,s.find('!').unwrap()));
    same("title \"Ehi!\"\nC8 |]", "T: Ehi!\nC8 |] % !test");
}

#[test]
fn lyrics_follow_their_voice() {
    let doc=parse("K: C\nV: A\nC4 z4 |\nw: Sì\nV: B\nD8 | E8 |]\nw: Do re\nV: A\n[CE]8 |]\nw: mai").unwrap();
    for (part,word) in doc.parts.iter().zip(["mai","re"]) {
        assert_eq!(part.measures[1].events[0].directives[0].argument.as_deref(),Some(word));
    }
}

#[test]
fn lyrics_reject_missing_extra_and_duplicate_words() {
    for body in ["w: la","C4 D4 |\nw: la","C8 |\nw: la la","C8 |\nw: -",
                 "@lyric(\"Ah\") C8 |\nw: la"] {
        assert_eq!(parse(&format!("K: C\n{body}")).unwrap_err().code,"E111");
    }
}
