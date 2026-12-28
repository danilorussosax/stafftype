use stafftype::{
    parse,
    svg::{render, Edition},
};

fn page(src: &str, edition: Edition) -> String {
    let mut doc = parse(src).unwrap();
    doc.style.insert("music-font".into(), edition.family().into());
    render(&doc).unwrap()
}

// Read absolute SVG coordinates of the first edge, before the return stroke.
fn edge(path: &str) -> Vec<f64> {
    path.split_once(" d=\"M").unwrap().1
        .split(['V','Z','"']).next().unwrap()
        .split([' ', 'L', 'C']).map(|s|s.parse().unwrap()).collect()
}

fn strips(svg: &str) -> Vec<Vec<f64>> {
    svg.split("class=\"beam-strip\"").skip(1).map(edge).collect()
}

#[test]
fn secondary_hooks_respect_subdivision_and_neighbor_distance() {
    for edition in Edition::ALL {
        let s = strips(&page("CD/EF/ G4 A |]", edition));
        assert_eq!(s.len(),5);
        // D starts an eighth. Its hook points to E, and the final hook returns.
        assert_eq!(s[3][0], s[1][0]);
        assert_eq!(s[4][2], s[2][2]);
        for (hook, span) in [(&s[3],&s[1]), (&s[4],&s[2])] {
            let width=hook[2]-hook[0];
            assert!(width>0. && 2.*width<=span[2]-span[0]+0.002);
            let slope=|p:&[f64]| (p[3]-p[1])/(p[2]-p[0]);
            assert!((slope(hook)-slope(span)).abs()<0.002);
        }
    }
}

#[test]
fn multiple_flags_clear_slur_tips_on_either_side() {
    for edition in Edition::ALL {
        for (src, code, sign) in [
            ("(C/4 c/4) z4 z3 z/ |]", "E244", -1.),
            ("z8 |] & (c/4 C/4) z4 z3 z/ |]", "E245", 1.),
        ] {
            let svg=page(src,edition);
            let glyph=format!("href=\"#g{code}\" transform=\"translate(");
            let flag=svg.split_once(&glyph).unwrap().1.split_once(' ').unwrap().1
                .split_once(')').unwrap().0.parse::<f64>().unwrap();
            let slur=edge(svg.split_once("class=\"slur\"").unwrap().1);
            assert!(sign*(slur[1]-flag)>1.0, "{edition:?} {code}");
        }
    }
}

#[test]
fn high_register_leap_and_turning_chords() {
    // Measured rise in staff spaces. Varying the available line width must not
    // cause a ledger-line leap to be echoed literally by its beam.
    for edition in Edition::ALL {
        let svg=page("meter 3/8\n([Ae]ae') | [fb][^e^g][=ea] | [^df][=dg][cd] |]",edition);
        let s=strips(&svg);
        assert_eq!(s.len(),6);
        let leap=s[0][1]-s[1][3];
        assert!((0.3..1.0).contains(&leap),"{edition:?} {leap}");
        assert_eq!(s[2][1],s[3][3]);
        assert!(s[4][1]<s[5][3]);
    }
}

#[test]
fn short_phrase_keeps_oblique_tangents() {
    for edition in Edition::ALL {
        let svg=page("(C/8 c/8) z4 z3 z3/4 |]",edition);
        let s=edge(svg.split_once("class=\"slur\"").unwrap().1);
        let start=(s[3]-s[1])/(s[2]-s[0]);
        let end=(s[7]-s[5])/(s[6]-s[4]);
        assert!((-2.0..-0.1).contains(&start),"{edition:?} {start}");
        assert!((0.1..2.0).contains(&end),"{edition:?} {end}");
    }
}
