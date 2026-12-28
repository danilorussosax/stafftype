use stafftype::{parse, svg::render};

fn svg(src: &str) -> String {
    render(&parse(src).unwrap()).unwrap()
}

#[test]
fn all_examples_use_embedded_outlines() {
    for s in [
        include_str!("../examples/cantabile.stf"),
        include_str!("../examples/continuita.stf"),
        include_str!("../examples/densita.stf"),
        include_str!("../examples/legato.stf"),
        include_str!("../examples/quartetto.stf"),
        include_str!("../examples/ritornello.stf"),
        include_str!("../examples/scala.stf"),
        include_str!("../examples/stile.stf"),
        include_str!("../examples/tecniche.stf"),
    ] {
        let out = svg(s);
        assert!(out.starts_with("<svg ") && out.ends_with("</svg>"));
        assert!(out.contains("id=\"gE050\""));
        // WOFF base64 may contain the letters NaN. Only check SVG geometry.
        let geometry=out.split("</style>").last().unwrap();
        assert!(!geometry.contains("NaN") && !geometry.contains("Infinity"));
        assert_eq!(out, svg(s));
        for reference in out.split("xlink:href=\"#").skip(1) {
            let id = reference.split('"').next().unwrap();
            assert_eq!(out.matches(&format!("id=\"{id}\"")).count(), 1);
        }
    }
}

#[test]
fn quartet_uses_common_rhythm_columns() {
    let out = svg(include_str!("../examples/quartetto.stf"));
    assert_eq!(out.matches("class=\"staff\"").count(), 4);
    assert_eq!(out.matches("class=\"event\"").count(), 23);
    for start in ["0/1", "1/2", "1/1"] {
        let xs: Vec<_> = out.split(&format!("data-start=\"{start}\"")).skip(1)
            .map(|s| s.split("data-x=\"").nth(1).unwrap().split('"').next().unwrap())
            .collect();
        assert_eq!(xs.len(), 4);
        assert!(xs.iter().all(|x| x == &xs[0]));
    }
    assert_eq!(out.matches("xlink:href=\"#gE262\"").count(), 2);
}

#[test]
fn signs_flags_dots_and_rests() {
    let out = svg("^F F =F _B C/ D3/2 z2 |]");
    for id in ["E262","E261","E260","E242","E1E7","E4E5"] {
        assert!(out.contains(&format!("id=\"g{id}\"")), "{id}");
    }
    assert_eq!(out.matches("xlink:href=\"#gE262\"").count(), 1);
}

#[test]
fn escaped_metadata_and_directives() {
    let out = svg("title \"A&B <C>\"\n@text(\"<script>\") C8 |]");
    assert!(out.contains("A&amp;B &lt;C&gt;") && out.contains("&lt;script&gt;"));
    assert!(!out.contains("<script>"));
}

#[test]
fn unsupported_figures_and_styles_are_diagnosed() {
    for src in ["C5 D3 |]", "style {\nmusic-font: \"Unknown\"\n}\nC8 |]",
                "style {\nmargin: 110mm\n}\nC8 |]"] {
        assert!(render(&parse(src).unwrap()).is_err());
    }
}

#[test]
fn systems_keep_connected_measures_together() {
    // Force an actual break on a narrow page even with optical spacing.
    let out = svg("style {\nmargin: 48mm\n}\nCDEF GABc | CDEF GABc | CDEF GABc- | cBAG FEDC |]");
    let systems: Vec<_> = out.split("class=\"staff\"").skip(1).collect();
    assert_eq!(systems.len(), 2);
    assert_eq!(systems[1].matches("class=\"measure\"").count(), 2);
}

#[test]
fn cli_svg() {
    let out = std::process::Command::new(env!("CARGO_BIN_EXE_stafftype"))
        .args(["--svg", "examples/scala.stf"]).output().unwrap();
    assert!(out.status.success());
    assert_eq!(String::from_utf8(out.stdout).unwrap().trim(), svg(include_str!("../examples/scala.stf")));
}

fn positions(out: &str) -> Vec<f64> {
    out.split("data-x=\"").skip(1)
        .map(|s| s.split('"').next().unwrap().parse().unwrap()).collect()
}

#[test]
fn three_kinds_of_continuation_across_the_same_break() {
    let out = svg(include_str!("../examples/continuita.stf"));
    let systems: Vec<_> = out.split("class=\"staff\"").skip(1).collect();
    assert_eq!(systems.len(), 2);
    for kind in ["slur", "tie"] {
        assert!(systems[0].contains(&format!("class=\"{kind}\" data-in=\"false\" data-out=\"true\"")));
        assert!(systems[1].contains(&format!("class=\"{kind}\" data-in=\"true\" data-out=\"false\"")));
    }
    assert!(systems.iter().all(|s| s.contains("class=\"hairpin\"")));
    assert_eq!(systems[0].matches("class=\"measure\"").count(), 4);
}

#[test]
fn long_phrase_can_span_more_than_two_lines() {
    let s = format!("@p @cresc ({}@f CDEF GABc) |]", "CDEF GABc | ".repeat(11));
    let out = svg(&s);
    let count = out.matches("class=\"staff\"").count();
    assert!(count >= 3);
    assert_eq!(out.matches("class=\"slur\"").count(), count);
    assert_eq!(out.matches("class=\"hairpin\"").count(), count);
    assert_eq!(out.matches("data-in=\"true\" data-out=\"true\"").count(), count-2);
}

#[test]
fn parallel_staves_keep_independent_spans() {
    let s = format!("pitch concert\nscore {{ soprano {{ ({}CDEF GABc) |] }} alto {{ {}C8 |] }} }}",
                    "CDEF GABc | ".repeat(7), "C8 | ".repeat(7));
    let out = svg(&s);
    let parts: Vec<_> = out.split("class=\"staff\"").skip(1).collect();
    assert!(parts.len() >= 4);
    for pair in parts.chunks_exact(2) {
        assert!(pair[0].contains("class=\"slur\""));
        assert!(!pair[1].contains("class=\"slur\""));
    }
}

#[test]
fn label_width_is_shared_by_the_notes_it_covers() {
    let out = svg("@text(\"Leggero\") CDEF @text(\"Tranquillo\") GABc |]");
    let xs = positions(&out);
    let gaps: Vec<_> = xs.windows(2).map(|p| p[1]-p[0]).collect();
    assert!((gaps[0]-gaps[1]).abs() < 0.01);
    assert!(xs[4]-xs[0] > 7.);
}

#[test]
fn accidental_stack_reserves_extra_space() {
    let out = svg("C2 [^C^D^F]2 G2 A2 |]");
    let xs = positions(&out);
    assert!(xs[1]-xs[0] > xs[3]-xs[2]+3.);
    assert_eq!(out.matches("xlink:href=\"#gE262\"").count(),3);
}

#[test]
fn vertical_space_grows_with_register_and_labels() {
    let height = |out: String| -> f64 {
        out.split("height=\"").nth(1).unwrap().split("mm").next().unwrap().parse().unwrap()
    };
    let normal=svg("pitch concert\nscore { concert a { G8 | } concert b { G8 | } }");
    let dense=svg("pitch concert\nscore { concert a { @fff C,,8 | } concert b { @text(\"Dolce\") @slap g''8 | } }");
    assert!(height(dense)>height(normal)+10.);
}

#[test]
fn text_style_and_wrapping_are_preserved() {
    let source = include_str!("../examples/cantabile.stf");
    let out = svg(source);
    assert!(out.contains("font-style=\"italic\""));
    assert!(out.contains("textLength=\""));
    assert!(out.contains(">il fiato</text>"));
    let title = "Fraseggio e articolazione ".repeat(9);
    let wrapped = svg(&format!("title \"{title}\"\nC8 |]"));
    assert!(wrapped.matches("text-anchor=\"middle\"").count()>1);
    for line in wrapped.split("textLength=\"").skip(1) {
        let w = line.split('"').next().unwrap().parse::<f64>().unwrap();
        assert!(w < 100.);
    }
}

#[test]
fn a_chord_keeps_each_dot_and_tie_when_reordered() {
    let out = svg("[CEG]3- [GCE]3 z2 |]");
    assert_eq!(out.matches("class=\"tie\"").count(),3);
    assert_eq!(out.matches("xlink:href=\"#gE1E7\"").count(),6);
}

#[test]
fn accidental_columns_share_space_only_with_vertical_clearance() {
    let sign_positions = |input: &str| -> Vec<String> {
        svg(input).split("xlink:href=\"#gE262\" transform=\"translate(")
            .skip(1).map(|s|s.split(' ').next().unwrap().to_string()).collect()
    };
    let spread=sign_positions("[^C^c]8 |]");
    let adjacent=sign_positions("[^C^D]8 |]");
    assert_eq!(spread.len(),2);
    assert_eq!(spread[0],spread[1]);
    assert_ne!(adjacent[0],adjacent[1]);
}

#[test]
fn chosen_font_controls_label_spacing() {
    let render = |name:&str| {
        let source=format!("style {{\ntext-font: \"{name}\"\n}}\n@text(\"espressivo\") C @text(\"dolce\") DEF GABc |]");
        let xs=positions(&svg(&source));
        xs[1]-xs[0]
    };
    assert!((render("Academico")-render("Libertinus Serif")).abs()>0.05);
}

#[test]
fn webfonts_and_text_outlines_are_local() {
    for name in ["Academico","Libertinus Serif","Crimson Pro"] {
        let doc=svg(&format!("title \"Été & città\"\nstyle {{\ntext-font: \"{name}\"\n}}\n@text(\"Più dolce in Si♭\") C8 |]"));
        assert_eq!(doc.matches("data:font/woff;base64,d09GR").count(),2);
        assert!(doc.contains("class=\"lettering\""));
        assert!(doc.contains("id=\"t0_C9\"") && doc.contains("id=\"t1_266D\""));
        assert!(doc.contains("SIL OPEN FONT LICENSE"));
        assert!(!doc.contains("url(http") && !doc.contains("href=\"http"));
    }
    assert!(!svg("C8 |]").contains("@font-face"));
    assert_eq!(svg("title \"Solo\"\nC8 |]").matches("@font-face").count(),1);
}

#[test]
fn missing_character_reports_its_codepoint() {
    let source=parse("title \"🎷\"\nC8 |]").unwrap();
    assert!(render(&source).unwrap_err().contains("U+1F3B7"));
}

#[test]
fn slurs_follow_the_whole_phrase() {
    for (s,side) in [("(CDEF G2 A2) |]","below"),("(cdef g2 a2) |]","above"),
                     ("(C2 E2 B2 c2) |]","above"),("(.C2 .D2 .E2 .F2) |]","below")] {
        assert!(svg(s).contains(&format!("class=\"slur\" data-in=\"false\" data-out=\"false\" data-side=\"{side}\"")));
    }
    let source=format!("({} CDEF cdef) |]", "CDEF G2 A2 | ".repeat(9));
    let out=svg(&source);
    assert!(out.matches("class=\"slur\"").count()>1);
    assert!(!out.contains("data-side=\"below\""));
}

#[test]
fn stems_articulations_and_chords_render_together() {
    let s=svg(include_str!("../examples/estremi.stf"));
    assert_eq!(s.matches("class=\"slur\"").count(),5);
    assert_eq!(s.matches("class=\"tie\"").count(),8);
    assert!(s.contains("data-side=\"below\"") && s.contains("data-side=\"above\""));
}

#[test]
fn webfonts_grow_with_unique_characters_only() {
    fn font(doc:&str)->&str {
        doc.split_once("data:font/woff;base64,").unwrap().1.split(')').next().unwrap()
    }
    let one=svg("title \"A\"\nC8 |]");
    let repeated=svg("title \"AAAA\"\nC8 |]");
    let two=svg("title \"AB\"\nC8 |]");
    assert_eq!(font(&one),font(&repeated));
    assert!(font(&two).len()>font(&one).len());
    assert!(svg(include_str!("../examples/cantabile.stf")).len()<90_000);
}

#[test]
fn stacked_seconds_have_parallel_ties_and_balanced_dots() {
    let doc=svg(include_str!("../examples/intrecci.stf"));
    let dots:Vec<f64>=doc.split("xlink:href=\"#gE1E7\" transform=\"translate(")
        .skip(1).map(|s|s.split_once(' ').unwrap().1.split(')').next().unwrap().parse().unwrap()).collect();
    assert_eq!(dots.len(),18);
    for pair in dots[..5].windows(2) {assert!((pair[1]-pair[0]-1.).abs()<0.001);}
    let ties:Vec<Vec<f64>>=doc.split("class=\"tie\"").skip(1).map(|s|
        s.split_once(" d=\"M").unwrap().1.split('L').next().unwrap().split([' ','C'])
            .map(|n|n.parse().unwrap()).collect()).collect();
    assert_eq!(ties.len(),9);
    for pair in ties[..5].windows(2) {
        for j in [0,2,4,6] {assert_eq!(pair[0][j],pair[1][j]);}
        for j in [1,3,5,7] {assert!(pair[1][j]-pair[0][j]>=0.499);}
    }
}

#[test]
fn short_scales_keep_natural_spacing_without_extra_breaks() {
    let doc=svg(include_str!("../examples/scala.stf"));
    let xs=positions(&doc);
    for group in xs.chunks_exact(8) {
        for p in group.windows(2) {assert!((p[1]-p[0]-2.5).abs()<0.002);}
    }
    for source in [include_str!("../examples/legato.stf"),include_str!("../examples/intrecci.stf")] {
        assert_eq!(svg(source).matches("class=\"staff\"").count(),1);
    }
}

#[test]
fn inner_peak_flattens_beam_and_preserves_minimum_stem() {
    for s in ["CGED C4 |]", "gBef c4 |]"] {
        let doc=svg(s);
        let lines=|width:&str| -> Vec<Vec<f64>> {
            doc.split(&format!("stroke-width=\"{width}\" d=\"M")).skip(1)
                .map(|p|p.split('"').next().unwrap().split([' ','L'])
                    .map(|n|n.parse().unwrap()).collect()).collect()
        };
        let beams:Vec<_>=lines("0.5").into_iter().filter(|b|b[0]!=b[2]).collect();
        assert_eq!(beams.len(),3);
        for b in beams {assert_eq!(b[1],b[3]);}
        let stems=lines("0.13");
        assert_eq!(stems.len(),5);
        for s in stems {assert!((s[1]-s[3]).abs()>=3.28);}
    }
}

#[test]
fn optical_layout_matches_reference_breaks() {
    for source in [include_str!("../examples/cantabile.stf"),
                   include_str!("../examples/estremi.stf"),
                   "CDEF GABc | CDEF GABc | CDEF GABc- | cBAG FEDC |]"] {
        let doc=svg(source);
        assert_eq!(doc.matches("class=\"staff\"").count(),1);
    }
}

#[test]
fn forte_clears_the_bottom_edge_of_the_beam() {
    let doc=svg(include_str!("../examples/cantabile.stf"));
    let y=doc.split_once("href=\"#gE522\" transform=\"translate(").unwrap().1
        .split_once(' ').unwrap().1.split(')').next().unwrap().parse::<f64>().unwrap();
    let mut bottom=4_f64;
    for path in doc.split("stroke-width=\"0.5\" d=\"M").skip(1) {
        let v:Vec<f64>=path.split('"').next().unwrap().split([' ','L'])
            .map(|n|n.parse().unwrap()).collect();
        bottom=bottom.max(v[1].max(v[3])+0.25);
    }
    assert!(y-1.776>bottom+0.5);
}

#[test]
fn chord_seconds_keep_a_visible_arc_after_dots() {
    let doc=svg(include_str!("../examples/intrecci.stf"));
    for tie in doc.split("class=\"tie\"").skip(1) {
        let p:Vec<f64>=tie.split_once(" d=\"M").unwrap().1.split('L').next().unwrap()
            .split([' ','C']).map(|v|v.parse().unwrap()).collect();
        assert!(p[6]-p[0]>=1.1);
    }
}

#[test]
fn triplet_does_not_inherit_the_highest_register_in_the_system() {
    fn number(src:&str)->String {
        let doc=svg(src);
        doc.split_once("href=\"#gE883\" transform=\"translate(").unwrap().1
            .split_once(' ').unwrap().1.split(')').next().unwrap().to_string()
    }
    assert_eq!(number("(3CDE F2 G4 | C8 |]"),number("(3CDE F2 G4 | c''8 |]"));
}

#[test]
fn fifth_measure_slur_clears_the_triplet_without_excess_height() {
    let doc=svg(include_str!("../examples/estremi.stf"));
    let bar=doc.split_once("data-number=\"5\"").unwrap().1.split("</g></g><g class=\"measure\"").next().unwrap();
    let v:Vec<f64>=bar.split_once("class=\"slur\"").unwrap().1.split_once(" d=\"M").unwrap().1
        .split('L').next().unwrap().split([' ','C']).map(|s|s.parse().unwrap()).collect();
    let (dx,dy)=(v[6]-v[0],v[7]-v[1]);
    assert!((0.0..0.55).contains(&v[1]) && (-3.5..-2.4).contains(&dy));
    let dist=|i:usize| ((v[i]-v[0])*dy-(v[i+1]-v[1])*dx)/dx.hypot(dy);
    let rise=(0..=500).map(|i|{
        let t=i as f64/500.;
        3.*t*(1.-t)*((1.-t)*dist(2)+t*dist(4))
    }).fold(0.,f64::max);
    // Outer cubic of the matched LilyPond 2.26 proof.
    assert!((rise-1.202).abs()<0.08,"{rise}");
}

#[test]
fn dense_chords_keep_outer_accidentals_close_and_all_ties_and_dots() {
    let doc=svg(include_str!("../examples/grappoli.stf"));
    assert_eq!(doc.matches("class=\"tie\"").count(),44);
    assert_eq!(doc.matches("href=\"#gE1E7\"").count(),54);
    let xs:Vec<f64>=doc.split("href=\"#gE262\" transform=\"translate(").skip(1)
        .map(|s|s.split(' ').next().unwrap().parse().unwrap()).collect();
    assert_eq!(xs.len(),5);
    for pair in [0,4,1,3,2].windows(2) {assert!(xs[pair[0]]-xs[pair[1]]>1.14);}
}

#[test]
fn quartet_keeps_simultaneous_attacks_aligned_across_systems() {
    let doc=svg(include_str!("../examples/dialoghi.stf"));
    assert_eq!(doc.matches("class=\"measure\"").count(),32);
    let mut attacks=std::collections::HashMap::new();
    for event in doc.split("class=\"event\"").skip(1) {
        let start=event.split_once("data-start=\"").unwrap().1.split('"').next().unwrap();
        let x=event.split_once("data-x=\"").unwrap().1.split('"').next().unwrap();
        assert_eq!(*attacks.entry(start).or_insert(x),x);
    }
}

#[test]
fn staggered_extremes_use_less_vertical_space_than_aligned_extremes() {
    fn height_of(lower:&str) -> f64 {
        let doc=svg(&format!("pitch concert\nscore {{ concert a {{ C,,,2 G2 G2 G2 | }} concert b {{ {lower} | }} }}"));
        doc.split_once("height=\"").unwrap().1.split("mm").next().unwrap().parse().unwrap()
    }
    assert!(height_of("g'''2 G2 G2 G2")>height_of("G2 G2 G2 g'''2")+2.);
}

#[test]
fn a_sustained_chord_keeps_its_tie_across_other_attacks() {
    let doc=svg("pitch concert\nscore { concert a { [CDEFG]3- [CDEFG]3 A2 | } concert b { C/ D/ E2 F3 G2 | } }");
    let xs=positions(&doc);
    assert_eq!(xs[0],xs[3]);
    assert_eq!(xs[1],xs[6]);
    assert!(xs[1]-xs[0]>4.4);
    assert_eq!(doc.matches("class=\"tie\"").count(),5);
}

#[test]
fn broken_ties_return_to_their_row_and_keep_the_same_direction() {
    let doc=svg(include_str!("../examples/continuita.stf"));
    let paths:Vec<_>=doc.split("class=\"tie\"").skip(1).collect();
    assert_eq!(paths.len(),2);
    for tie in paths {
        let v:Vec<f64>=tie.split_once(" d=\"M").unwrap().1.split('L').next().unwrap()
            .split([' ','C']).map(|s|s.parse().unwrap()).collect();
        assert_eq!(v[1],v[7]);
        assert_eq!(v[3],v[5]);
        assert!((0.42..0.66).contains(&(0.75*(v[3]-v[1]))));
    }
}

#[test]
fn secondary_beams_and_stem_overhangs_share_one_slope() {
    let doc=svg("C/D/E/F/ G2 A4 |]");
    let group=doc.split_once("class=\"beam\"").unwrap().1.split("</g>").next().unwrap();
    let slopes:Vec<_>=group.split("stroke-width=\"0.5\" d=\"M").skip(1).map(|p|{
        let v:Vec<f64>=p.split('"').next().unwrap().split([' ','L']).map(|n|n.parse().unwrap()).collect();
        (v[3]-v[1])/(v[2]-v[0])
    }).collect();
    assert_eq!(slopes.len(),6);
    assert!((-0.26..-0.05).contains(&slopes[0]));
    assert!(slopes.iter().all(|s|(s-slopes[0]).abs()<0.0015));
}

#[test]
fn beam_angle_is_close_to_matched_triplet_and_scale() {
    let doc=svg(include_str!("../examples/estremi.stf"));
    let bar=doc.split_once("data-number=\"5\"").unwrap().1.split("data-number=\"6\"").next().unwrap();
    let angles:Vec<_>=bar.split("class=\"beam\"").skip(1).map(|g|{
        let v:Vec<f64>=g.split_once(" d=\"M").unwrap().1.split('"').next().unwrap()
            .split([' ','L']).map(|n|n.parse().unwrap()).collect();
        (v[3]-v[1]).atan2(v[2]-v[0]).to_degrees()
    }).collect();
    assert_eq!(angles.len(),2);
    assert!((angles[0]+8.18).abs()<0.8 && (angles[1]+10.39).abs()<0.8);
}

#[test]
fn orchestral_spacing_follows_ink_and_explicit_style() {
    fn origins(svg:&str)->Vec<f64> {
        svg.split("class=\"staff\"").skip(1).map(|g|
            g.split_once("<g transform=\"translate(0 ").unwrap().1
             .split(')').next().unwrap().parse().unwrap()).collect()
    }
    let source=include_str!("../examples/ottetto.stf");
    let y=origins(&svg(source));
    assert_eq!(y.len(),8);
    assert!(y.windows(2).all(|p|p[1]-p[0]>=9.));
    assert!(y[7]-y[0]<75.);
    let wide=source.replace("score {","style {\nstaff-spacing: 21mm\n}\nscore {");
    let y=origins(&svg(&wide));
    assert_eq!(y.len(),8);
    assert!(y.windows(2).all(|p|p[1]-p[0]>=15.999));
}

#[test]
fn facing_stems_receive_more_optical_space() {
    let xs=positions(&svg("A2 c2 A2 c2 |]"));
    assert!(xs[1]-xs[0]>xs[2]-xs[1]+0.12,"{xs:?}");
    assert!((xs[3]-xs[2]-(xs[1]-xs[0])).abs()<0.002);
}

#[test]
fn head_side_tips_clear_their_notes_and_staff_lines() {
    let doc=svg(include_str!("../examples/estremi.stf"));
    let v:Vec<f64>=doc.split_once("class=\"slur\"").unwrap().1.split_once(" d=\"M").unwrap().1
        .split('L').next().unwrap().split([' ','C']).map(|s|s.parse().unwrap()).collect();
    assert!((v[1]-6.04).abs()<0.1);
    assert!((v[7]-3.54).abs()<0.1);
}

#[test]
fn unrelated_low_note_does_not_displace_piano() {
    fn baseline(source:&str)->f64 {
        let doc=svg(source);
        doc.split_once("href=\"#gE520\" transform=\"translate(").unwrap().1
           .split_once(' ').unwrap().1.split(')').next().unwrap().parse().unwrap()
    }
    let simple=baseline("@p G4 G4 |]");
    assert_eq!(simple,baseline("@p G4 C,,,4 |]"));
    assert!(baseline("@p C,,,4 G4 |]")>simple+5.);
}
