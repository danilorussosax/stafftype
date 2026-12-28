use crate::*;
use std::collections::{HashSet,HashMap};
mod music;
mod cross;
mod signs;
pub(crate) fn valid_label(name: &str, text: &str) -> bool {
    let label = if name == "lyric" { text.trim_end_matches(['-', '_']) } else { text };
    text.len() <= 128 && !label.trim().is_empty()
}
struct Parser<'a>{tokens:Vec<Token<'a>>,i:usize}
pub(crate) fn parse(src: &str, compact: bool) -> Result<Document> {
    Parser { tokens: lex(src)?, i: 0 }.document(compact)
}
impl<'a> Parser<'a>{
 fn tok(&self)->Token<'a>{self.tokens[self.i]}
 fn s(&self)->&'a str{self.tok().raw}
 fn take(&mut self)->&'a str{let t=self.tok();if t.kind!=Kind::Eof{self.i+=1}t.raw}
 fn eat(&mut self,s:&str)->bool{if self.s()==s{self.take();true}else{false}}
 fn err(&self,code:&'static str,msg:impl Into<String>)->Error{Error::new(self.tok().pos,code,msg)}
 fn need(&mut self,s:&str)->Result<()>{if !self.eat(s){return Err(self.err("E100",format!("Atteso {s:?}, trovato {:?}",self.s())))} Ok(())}
 fn lines(&mut self){while self.tok().kind==Kind::Eol{self.take();}}
 fn tight(&self)->Result<()>{if self.tok().gap{return Err(self.err("E100","Spazio non ammesso"))}Ok(())}
 fn string(&mut self)->Result<String>{
 if self.tok().kind!=Kind::String{return Err(self.err("E100","Stringa attesa"))}
 let s=self.take();let mut it=s[1..s.len()-1].chars();let mut out=String::new();
 while let Some(c)=it.next(){out.push(if c=='\\'{it.next().unwrap()}else{c});}Ok(out)
 }
 fn int(&mut self)->Result<u128>{
 let n=self.s().parse::<u32>().ok().filter(|_|!self.s().starts_with('0')).ok_or_else(||self.err("E101","Atteso intero positivo entro 32 bit"))?;
 self.take();Ok(n.into())
 }
 fn field_value(&mut self)->Result<String>{
 if self.tok().kind==Kind::String{return self.string()}
 let mut v=String::new();
 while !matches!(self.tok().kind,Kind::Eol|Kind::Eof){
 if !v.is_empty(){self.tight()?} v.push_str(self.take());
 }
 Ok(v)
 }
 fn header(&mut self,style:bool)->Result<BTreeMap<String,String>>{
 let mut out=BTreeMap::new();self.lines();
 while self.tok().kind==Kind::Word && (style||!matches!(self.s(),"style"|"score")){
 let t=self.tok();let k=self.take();
 if style{self.need(":")?}else if !self.tok().gap{return Err(self.err("E100","Spazio richiesto dopo il campo"))}
 let quoted=self.tok().kind==Kind::String;
 let v=self.field_value()?;
 let valid=if style{match k{
 "music-font"|"text-font"=>quoted,
 "engraving"=>quoted && matches!(v.as_str(),"Henle"|"Standard"),
 "weight"=>!quoted && matches!(v.as_str(),"light"|"regular"),
 "part-breaks"=>!quoted && matches!(v.as_str(),"auto"|"score"),
 "header"|"footer"=>quoted,
 "first-page"=>!quoted && v.parse::<u16>().is_ok_and(|n|n>0),
 "hide-empty"|"multi-rests"=>!quoted && matches!(v.as_str(),"on"|"off"),
 "break-after"|"page-after"=>quoted && !v.trim().is_empty() && v.split_whitespace().all(|n|n.parse::<usize>().is_ok_and(|i|i>0)),
 "page"=>!quoted&&matches!(v.as_str(),"A3"|"A4"|"A5"|"B4"|"Letter"|"Legal"),
 "page-width"|"page-height"|"part-size"|"part-pitch"|"margin"|"staff-size"|"staff-spacing"|"system-spacing"=>!quoted&&valid_mm(&v),
 _=>false
 }}else{match k{
 "title"|"composer"=>quoted,
 "clef"=>!quoted&&Clef::read(&v).is_some(),
 "instrument"=>!quoted&&Instrument::read(&v).is_some(),
 "pitch"=>!quoted&&matches!(v.as_str(),"concert"|"written"),
 "key"=>!quoted&&pitch::key(&v).is_some(),
 "tempo"=>!quoted&&positive(&v).is_some(),
 "meter"|"unit"=>!quoted&&fraction(&v).is_some_and(|x|k=="meter"||x.0==1),
 _=>false
 }};
 if !valid||out.insert(k.to_owned(),v).is_some(){return Err(Error::new(t.pos,"E110",format!("Campo non valido o duplicato: {k}")))}
 if self.tok().kind!=Kind::Eol{return Err(self.err("E100","Attesa fine riga"))}self.lines();
 }
 Ok(out)
 }
 fn staff(&mut self,doc:&mut Document,ids:&mut HashSet<&'a str>)->Result<()> {
  let ins=Instrument::read(self.s()).ok_or_else(||self.err("E301","Strumento atteso"))?;
  let mut id=self.take();self.lines();
  let clef_field=self.s()=="clef" && self.tokens[self.i+1..].iter()
   .find(|t|t.kind!=Kind::Eol).is_some_and(|t|t.raw!="{");
  if self.tok().kind==Kind::Word && !clef_field {id=self.take();self.lines();}
  if !ids.insert(id){return Err(self.err("E301","Nome della parte duplicato"))}
  let clef=if self.eat("clef") {
   let c=Clef::read(self.s()).ok_or_else(||self.err("E303","Chiave attesa: treble, bass, alto, tenor"))?;
   self.take();self.lines();Some(c)
  }else{None};
  self.need("{")?;
  self.voices(doc,id,ins,clef)?;
  self.need("}")?;self.lines();
  Ok(())
 }
 fn voices(&mut self,doc:&mut Document,id:&str,ins:Instrument,clef:Option<Clef>)->Result<()> {
  let clef=clef.or_else(||doc.fields.get("clef").and_then(|v|Clef::read(v))).unwrap_or_default();
  let start=doc.parts.len();
  for index in 0..4 {
   let name=if index==0 {id.to_owned()}else{format!("{id}.{}",index+1)};
   let mut part=self.part(&name,ins,doc)?;
   if let Some(first)=doc.parts.first() {
    if first.initial_repeat!=part.initial_repeat ||first.measures.iter().map(|m|&m.bar).ne(part.measures.iter().map(|m|&m.bar)) {
     return Err(self.err("E302",format!("Battute o stanghette discordanti tra {} e {name}",first.id)))
    }
   }
   let another=self.s()=="&";
   if index==3 && another {return Err(self.err("E305","Massimo quattro voci per rigo"))}
   part.clef=clef;
   part.voice=match index {
    0 if !another=>Voice::Single,0=>Voice::Upper,1=>Voice::Lower,2=>Voice::Third,_=>Voice::Fourth
   };
   doc.parts.push(part);
   if !another {break;}
   self.take(); self.lines();
  }
  // A clef belongs to the physical staff. Walk the primary timeline
  // once per voice, including changes under sustained secondary notes.
  let changes:Vec<_>=doc.parts[start].measures.iter().flat_map(|m|&m.events)
    .filter_map(|e|e.change.map(|c|(e.start,c))).collect();
  for part in &mut doc.parts[start..] {
   let mut active=clef;
   let mut pending=changes.iter().peekable();
   for e in part.measures.iter_mut().flat_map(|m|&mut m.events) {
    if e.change.is_some() && !part.voice.primary() {
     return Err(Error::new(e.pos,"E306","Indica la chiave nella prima voce del rigo"))
    }
    if e.change==Some(active) {e.change=None;}
    while let Some(&&(t,c))=pending.peek() {
     if t.0.checked_mul(e.start.1).ok_or_else(||self.overflow())?
       >e.start.0.checked_mul(t.1).ok_or_else(||self.overflow())? {break}
     active=c;pending.next();
     if t==e.start {e.beam_previous=false;}
    }
    e.clef=active;e.voice=part.voice;
   }
  }
  // Recover ordinary stem directions where only one voice sounds.
  let parts=&mut doc.parts[start..];
  if parts.len()>1 {
   for m in 0..parts[0].measures.len() {
    let mut active=parts.iter_mut().filter(|p|p.measures[m].events.iter().any(|e|!e.spacer));
    if let Some(p)=active.next() && active.next().is_none() {
     for e in &mut p.measures[m].events { e.voice=Voice::Single; }
    }
   }
  }
  Ok(())
 }
 fn items(&mut self,doc:&mut Document,ids:&mut HashSet<&'a str>,depth:usize)->Result<()> {
  while self.s()!="}" {
   if !matches!(self.s(),"group"|"brace") {self.staff(doc,ids)?;continue;}
   if depth>=16 {return Err(self.err("E304","Troppi livelli di gruppi"))}
   let brace=self.take()=="brace";
   if self.tok().kind!=Kind::Word {return Err(self.err("E304","Nome del gruppo atteso"))}
   let name=self.take().to_string();
   self.lines();self.need("{")?;self.lines();
   let start=doc.parts.len();
   let slot=doc.groups.len();
   doc.groups.push(StaffGroup{name,start,end:start,brace,depth});
   self.items(doc,ids,depth+1)?;
   if doc.parts[start..].iter().filter(|p|p.voice.primary()).count()<2 {
    return Err(self.err("E304","Servono almeno due pentagrammi nel gruppo"))
   }
   doc.groups[slot].end=doc.parts.len();
   self.need("}")?;self.lines();
  }
  Ok(())
 }
 fn document(&mut self,compact:bool)->Result<Document>{
 let fields=self.header(false)?;
 let mut style=if self.eat("style"){
 self.lines();self.need("{")?;
 if self.tok().kind!=Kind::Eol{return Err(self.err("E100","Attesa fine riga dopo {"))}
 let m=self.header(true)?;self.need("}")?;self.lines();m
 }else{BTreeMap::new()};
 for (k,v) in [("music-font","Bravura"),("text-font","Libertinus Serif"),("staff-size","7mm"),("staff-spacing","9mm"),("system-spacing","20mm"),("page","A4"),("margin","18mm")]{style.entry(k.into()).or_insert_with(||v.into());}
 if style.contains_key("page-width")!=style.contains_key("page-height"){
    return Err(self.err("E110","Specificare sia page-width sia page-height"))
 }
 let mut doc=Document{
 meter:fields.get("meter").and_then(|v|fraction(v)).unwrap_or(Time(4,4)),
 unit:fields.get("unit").and_then(|v|fraction(v)).unwrap_or(Time(1,8)),
 tempo:fields.get("tempo").and_then(|v|positive(v)).unwrap_or(120),
 concert:fields.get("pitch").is_some_and(|v|v=="concert"),
 fifths:fields.get("key").and_then(|v|pitch::key(v)).unwrap_or(0),
 fields,style,parts:Vec::new(),groups:Vec::new()};
 if self.eat("score"){
 if !doc.concert||doc.fields.contains_key("instrument"){return Err(self.err("E301","score richiede pitch concert e nessun campo instrument"))}
 self.lines();self.need("{")?;self.lines();
 let mut ids=HashSet::new();
 self.items(&mut doc,&mut ids,0)?;
 if doc.parts.len()<if compact {1}else{2} {return Err(self.err("E301","Servono almeno due parti"))}
 self.need("}")?;self.lines();
 }else{
 let id=doc.fields.get("instrument").map_or("concert",String::as_str).to_owned();
 self.voices(&mut doc,&id,Instrument::read(&id).unwrap(),None)?;
 }
 if self.tok().kind!=Kind::Eof{return Err(self.err("E100","Testo inatteso dopo la musica"))}
 cross::resolve(&mut doc)?;
 Ok(doc)
 }
}
fn positive(v:&str)->Option<u32>{v.bytes().all(|c|c.is_ascii_digit()).then_some(())?;v.parse().ok().filter(|_|!v.starts_with('0'))}
fn fraction(v:&str)->Option<Time>{let(n,d)=v.split_once('/')?;let d=positive(d)?;d.is_power_of_two().then_some(Time(positive(n)?.into(),d.into()))}
fn valid_mm(v:&str)->bool{
 let Some(n)=v.strip_suffix("mm") else{return false};
 let (a,b)=n.split_once('.').unwrap_or((n,"0"));
 !a.is_empty()&&!b.is_empty()&&(a=="0"||!a.starts_with('0'))&&a.bytes().chain(b.bytes()).all(|c|c.is_ascii_digit())&&n.bytes().any(|c|matches!(c,b'1'..=b'9'))
}
