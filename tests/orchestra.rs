use stafftype::{parse,svg::render,Clef,Pitch,Voice};

fn proof(src:&str)->String {render(&parse(src).unwrap()).unwrap()}
fn coords(svg:&str,marker:&str)->Vec<(f64,f64)> {
    svg.split(marker).skip(1).map(|s|{
        let (x,y)=s.split_once(')').unwrap().0.split_once(' ').unwrap();
        (x.parse().unwrap(),y.parse().unwrap())
    }).collect()
}
#[test]
fn written_middle_c_keeps_its_pitch(){
    let c=Pitch{step:0,octave:4,alter:0};
    for (clef,row,glyph) in [(Clef::Treble,5.,"E050"),(Clef::Bass,-1.,"E062"),
        (Clef::Alto,2.,"E05C"),(Clef::Tenor,1.,"E05C")] {
        let doc=parse(&format!("clef {}\nC8 |]",clef.name())).unwrap();
        let event=&doc.parts[0].measures[0].events[0];
        assert_eq!(event.sounding,[c]);
        assert_eq!(event.clef.row(c),row);
        let svg=render(&doc).unwrap();
        assert!(svg.contains(&format!("#g{glyph}\"")));
        assert_eq!(coords(&svg,"#gE0A2\" transform=\"translate(")[0].1,row);
    }
}
#[test]
fn stems_and_shared_time(){
    let svg=proof("c2 d2 e2 f2 |] & C4 F4 |]");
    assert_eq!(svg.matches("class=\"staff\"").count(),1);
    let voices:Vec<_>=svg.split("class=\"voice\"").skip(1).collect();
    assert_eq!(voices.len(),2);
    let xs=|s:&str|s.split("data-x=\"").skip(1).map(|s|s.split('"').next().unwrap().parse::<f64>().unwrap()).collect::<Vec<_>>();
    assert_eq!(xs(voices[1]),[xs(voices[0])[0],xs(voices[0])[2]]);
    for (i,s) in voices.iter().enumerate(){
        let path=s.split("stroke-width=\"0.13\" d=\"M").nth(1).unwrap();
        let (a,b)=path.split('"').next().unwrap().split_once('L').unwrap();
        let y=|v:&str|v.split_once(' ').unwrap().1.parse::<f64>().unwrap();
        assert_eq!(y(a)>y(b),i==0);
    }
}
#[test]
fn share_unisons_separate_seconds(){
    let svg=proof("c4 c4 |] & c4 B4 |]");
    let heads=coords(&svg,"#gE0A3\" transform=\"translate(");
    assert_eq!(heads[0],heads[2]);
    assert!(heads[3].0-heads[1].0>1.2);
}
#[test]
fn competing_accidentals(){
    let svg=proof("^c4 d4 |] & _B4 A4 |]");
    let sharp=coords(&svg,"#gE262\" transform=\"translate(")[0];
    let flat=coords(&svg,"#gE260\" transform=\"translate(")[0];
    assert!(flat.0+0.9<sharp.0);
}
#[test]
fn rest_clears_opposing_head(){
    let svg=proof("z2 z2 z2 z2 |] & f2 C2 C2 C2 |]");
    let rests=coords(&svg,"#gE4E5\" transform=\"translate(");
    assert!(rests[0].1<=-2.);
    assert_eq!(rests[1].1,0.);
}
#[test]
fn grouping_counts_staves_not_streams(){
    for (src,n,v,g,systems) in [(include_str!("../examples/sinfonia.stf"),11,12,3,2),
        (include_str!("../examples/divisi.stf"),4,7,1,1)]{
        let d=parse(src).unwrap();
        assert_eq!(d.parts.len(),v);
        assert_eq!(d.parts.iter().filter(|p|p.voice!=Voice::Lower).count(),n);
        assert_eq!(d.groups.len(),g);
        let svg=render(&d).unwrap();
        assert_eq!(svg.matches("class=\"staff\"").count(),n*systems);
        assert_eq!(svg.matches("class=\"staff-group\"").count(),g*systems);
        assert_eq!(svg.matches("class=\"voice\"").count(),v*systems);
    }
}
#[test]
fn legacy_identifiers_and_clef_override(){
    let d=parse("clef bass\npitch concert\nscore { concert group { C8 |] } concert clef { D8 |] } concert V clef tenor { E8 |] } }").unwrap();
    assert_eq!(d.parts[0].clef,Clef::Bass);
    assert_eq!(d.parts[1].id,"clef");
    assert_eq!(d.parts[2].clef,Clef::Tenor);
}
#[test]
fn invalid_parts(){
    for (src,code) in [("C8 |] & C4 |]","E201"),("C8 |] & C8 | C8 |]","E302"),
        ("C8 |] & G8 |] & E8 |] & A8 |] & B8 |]","E305"),
        ("pitch concert\nscore { concert A clef unknown { C8 |] } }","E303"),
        ("pitch concert\nscore { group X { concert A { C8 |] & D8 |] } } }","E304")]{
        assert_eq!(parse(src).unwrap_err().code,code,"{src}");
    }
}

#[test]
fn signatures_follow_clef_not_transposition(){
    for (clef,sharp,flat) in [
        ("treble",[0.,1.5,-0.5,1.,2.5,0.5,2.],[2.,0.5,2.5,1.,3.,1.5,3.5]),
        ("bass",[1.,2.5,0.5,2.,3.5,1.5,3.],[3.,1.5,3.5,2.,4.,2.5,4.5]),
        ("alto",[0.5,2.,0.,1.5,3.,1.,2.5],[2.5,1.,3.,1.5,3.5,2.,4.]),
        ("tenor",[3.,1.,2.5,0.5,2.,0.,1.5],[1.5,0.,2.,0.5,2.5,1.,3.])
    ] {
        for (key,code,expected) in [("C#","E262",sharp),("Cb","E260",flat)] {
            let svg=proof(&format!("clef {clef}\nkey {key}\nz8 |]"));
            let top=coords(&svg,"<g transform=\"translate(")[0].1;
            let signs=coords(&svg,&format!("#g{code}\" transform=\"translate("));
            assert_eq!(signs.len(),7);
            for ((_,y),row) in signs.iter().zip(expected){
                assert!((y-top-row).abs()<0.002,"{clef} {key}");
            }
        }
    }
}
