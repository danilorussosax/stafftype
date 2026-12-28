use stafftype::{parse,lex,Kind,Time,Pitch};
#[test]
fn manual_examples(){
 let doc=include_str!("../Stafftype-Grammatica.md");
 let cases:Vec<_>=doc.split("\x60\x60\x60stafftype\n").skip(1).map(|s|s.split("\x60\x60\x60").next().unwrap()).collect();
 assert_eq!(cases.len(),6);
 let mut bars=0;
 for source in cases{
 let d=parse(source).unwrap_or_else(|e|panic!("{source}\n{e}"));
 bars+=d.parts.iter().map(|p|p.measures.len()).sum::<usize>();
 }
 assert_eq!(bars,22);
}
#[test]
fn diagnostic_table(){
 for (s,code) in [("C/0 D8 |]","E101"),("[C2EG]8 |]","E102"),("CDEF GAB |","E201"),("C8 z |","E202"),("(3CD |","E203"),("C4-D4 |]","E204"),("@cresc C8 |]","E205"),("C8 :|","E206")]{
 let e=parse(s).unwrap_err();assert_eq!(e.code,code,"{s}");assert_eq!(e.measure,1);
 }
 let e=parse("CDEF GAB |").unwrap_err();assert_eq!(e.pos.column,10);assert!(e.message.contains("1/8"));
}
#[test]
fn beams_and_timing(){
 let d=parse("CDEF GABc | C3/2D/ E2 [CEG]2 z2 |]").unwrap();
 let m=&d.parts[0].measures;
 assert_eq!(m[0].events.iter().map(|e|e.beam_previous).collect::<Vec<_>>(),[false,true,true,true,false,true,true,true]);
 let e=&m[1].events;
 assert_eq!(e.len(),5);assert_eq!(e[0].duration,Time(3,16));assert_eq!(e[1].start,Time(19,16));assert_eq!(e[3].written.len(),3);assert!(e[4].written.is_empty());
}
#[test]
fn triplets(){
 let d=parse("(3CDE (3FGA B2 c2 |]").unwrap();
 let e=&d.parts[0].measures[0].events;
 assert_eq!(e[2].triplet,3);assert_eq!(e[3].start,Time(1,4));assert_eq!(e[0].duration,Time(1,12));assert_eq!(e[6].start,Time(1,2));
}
#[test]
fn accidental_scope(){
 let d=parse("^F8- | F4 F4 |]").unwrap();
 let e=&d.parts[0].measures[1].events;
 assert_eq!(e[0].written[0].alter,1);assert_eq!(e[1].written[0].alter,0);
 let d=parse("key G\n=F2 F2 f2 F2 | F8 |]").unwrap();
 let a:Vec<_>=d.parts[0].measures.iter().flat_map(|m|&m.events).map(|e|e.written[0].alter).collect();
 assert_eq!(a,[0,0,1,0,1]);
}
#[test]
fn transposition(){
 for (name,step,octave,fifths) in [("alto",5,4,1),("soprano",1,4,0),("baritone",5,5,1),("tenor",1,5,0)]{
 let d=parse(&format!("instrument {name}\nkey Gm\npitch concert\nC8 |]")).unwrap();
 let p=&d.parts[0];assert_eq!(p.written_fifths,fifths);assert_eq!(p.measures[0].events[0].written[0],Pitch{step,octave,alter:0});
 }
 let d=parse("instrument alto\n^C8 |]").unwrap();
 assert_eq!(d.parts[0].measures[0].events[0].sounding[0],Pitch{step:2,octave:3,alter:0});
}
#[test]
fn unicode_comments_and_lines(){
 let d=parse("title \"Caffè % \\\"test\\\"\" % commento\r\ntempo 90\r@text(\"più\") C8 |]").unwrap();
 assert_eq!(d.fields["title"],"Caffè % \"test\"");assert_eq!(d.tempo,90);
 let t=lex("@text(\"più\") C8 |]").unwrap();
 let c=t.iter().find(|t|t.kind==Kind::Note).unwrap();assert_eq!(c.pos.column,14);assert_eq!(c.pos.byte,14);
}
#[test]
fn invalid_documents(){
 for s in ["","C8","C8 |] D8 |","C 8 |","C2/ D6 |","^ C8 |","[C E]8 |","[CC]8 |","(C8) |","@slap z8 |","@p @f C8 |","@bogus C8 |","(3(3CDE F6 |","@end C8 |","|: C8 |","C8- |","key G#\nC8 |","meter 4/3\nC8 |","unit 3/8\nC8 |","tempo 0\nC8 |","key C\nkey C\nC8 |","title \"bad\\q\"\nC8 |","style {\nmargin: 0mm\n}\nC8 |","score {alto {C8 |} tenor {C8 |}}","pitch concert\nscore {alto {C8 |} alto {C8 |}}","pitch concert\nscore {alto {C8 |} tenor {C8 |]}}"]{
 assert!(parse(s).is_err(),"accepted {s}");
 }
}
#[test]
fn named_parts(){
 let d=parse("pitch concert\nscore {alto primo {C8 |} alto secondo {D8 |}}").unwrap();
 assert_eq!(d.parts[1].id,"secondo");
}
