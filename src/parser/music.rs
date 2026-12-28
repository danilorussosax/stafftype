use super::*;
#[derive(Default)]
struct State{
 repeat:bool,slur:bool,hairpin:bool,groups:Vec<Group>,
 pedal:bool,octave:i32,trill:bool,gliss:bool,
 tied:Vec<Pitch>,acc:HashMap<(u8,i32),i32>,
}
// An inner group occupies a single slot of its parent. Leaf counts
// determine the printed span independently of the exact rational duration.
struct Group { n:u8, slots:u8, leaves:usize, nested:bool }
impl State {
    fn complete(&mut self, prior:&mut [Event], current:&mut Event) {
        for g in &mut self.groups { g.leaves+=1; }
        while let Some(g)=self.groups.last_mut() {
            g.slots+=1;
            if g.slots<g.n { break; }
            let g=self.groups.pop().unwrap();
            if g.nested || !self.groups.is_empty() {
                current.nested.push((g.n,g.leaves));
            } else {
                let start=prior.len()+1-g.leaves;
                for (j,e) in prior[start..].iter_mut().chain(std::iter::once(&mut *current)).enumerate() {
                    e.triplet=(j+1) as u8;
                    e.tuplet=g.n;
                }
            }
        }
    }
}
impl<'a> Parser<'a>{
 pub(super) fn part(&mut self,id:&str,instrument:Instrument,doc:&Document)->Result<Part>{
 self.lines();
 let initial_repeat=self.eat("|:");
 let mut state=State{repeat:initial_repeat,..Default::default()};
 let mut measures=vec![];
 let mut now=Time(0,1);
 self.lines();
 let mut measure=1;
 let mut meter=doc.meter;
 let mut fifths=doc.fifths;
 let mut minor=doc.fields.get("key").is_some_and(|s|s.ends_with('m'));
 let result=(||{
 loop{
 if let Some(first)=doc.parts.first().and_then(|p|p.measures.get(measure-1)){
  meter=first.meter;minor=first.minor;
  fifths=first.fifths-if doc.concert {doc.parts[0].instrument.fifths()}else{0};
 }
 let mut seen=HashSet::new();
 while matches!(self.s(),"@key"|"@meter") {
  if measure==1 || !doc.parts.is_empty() || !seen.insert(self.s()){
   return Err(self.err("E208","Cambio di metro o tonalità atteso nella prima parte, dopo la prima battuta"))
  }
  let key=self.take()=="@key";
  self.need("(")?;let v=self.string()?;self.need(")")?;self.lines();
  if key {fifths=pitch::key(&v).ok_or_else(||self.err("E208","Tonalità non valida"))?;minor=v.ends_with('m');}
  else {meter=fraction(&v).ok_or_else(||self.err("E208","Metro non valido"))?;}
 }
 let m=self.measure(&mut state,&mut now,doc,instrument,meter,fifths,minor)?;
 let last=m.bar=="|]";
 measures.push(m);self.lines();
 if matches!(self.s(),"}"|"&"|""){break}
 if last{return Err(self.err("E100","Musica dopo la stanghetta finale"))}
 measure+=1;
 }
 if state.pedal{return Err(self.err("E209","Chiudi il pedale con @release"))}
 if state.octave!=0{return Err(self.err("E209","Chiudi la linea d’ottava con @loco"))}
 if state.trill{return Err(self.err("E209","Chiudi il trillo con @trillend"))}
 if state.gliss{return Err(self.err("E209","Glissando senza nota d’arrivo"))}
 if state.repeat{return Err(self.err("E206","Manca :|"))}
 if state.hairpin{return Err(self.err("E205","Chiudi la forcella con una dinamica o @end"))}
 if !state.tied.is_empty(){return Err(self.err("E204","Legatura di valore senza arrivo"))}
 if state.slur{return Err(self.err("E207","Legatura di espressione aperta"))}
 Ok(())
 })();
 result.map_err(|mut e:Error|{e.part=Some(id.into());e.measure=measure;e})?;
 let concert_fifths=doc.fifths-if doc.concert{0}else{instrument.fifths()};
 Ok(Part{clef:Clef::Treble,voice:Voice::Single,id:id.into(),instrument,initial_repeat,measures,concert_fifths,written_fifths:concert_fifths+instrument.fifths()})
 }

 fn measure(&mut self,state:&mut State,now:&mut Time,doc:&Document,ins:Instrument,meter:Time,fifths:i32,minor:bool)->Result<Measure>{
 state.acc.clear();
 let mut events=vec![];let mut total=Time(0,1);
 let mut beam=false;
 while self.tok().kind!=Kind::Bar{
 if self.s().is_empty()||self.s()=="}"{return Err(self.err("E100","Attesa musica con stanghetta finale"))}
 let adjacent=!self.tok().gap;
 let mut event=self.event(state,*now,doc,ins,fifths)?;
 let mut duration=event.nominal;
 for g in &state.groups {
    duration=duration.scale(if g.n==3 {2}else{4},g.n.into()).ok_or_else(||self.overflow())?;
 }
 event.duration=duration;
 state.complete(&mut events,&mut event);
 let short=!event.written.is_empty()&&event.nominal.0<=((event.nominal.1-1)/4);
 event.beam_previous=short&&beam&&adjacent&&event.change.is_none();
 beam=short;
 total=total.sum(event.duration).ok_or_else(||self.overflow())?;
 *now=now.sum(event.duration).ok_or_else(||self.overflow())?;
 events.push(event);self.lines();
 }
 if events.is_empty(){return Err(self.err("E100","Battuta vuota"))}
 if !state.groups.is_empty(){return Err(self.err("E203","Gruppo irregolare incompleto"))}
 if self.s()!="|"{
 if state.gliss{return Err(self.err("E209","Glissando oltre stanghetta non semplice"))}
 if state.slur{return Err(self.err("E207","Legatura di espressione oltre una stanghetta non semplice"))}
 if !state.tied.is_empty(){return Err(self.err("E204","Legatura di valore senza arrivo valido"))}
 }
 match self.s(){
 "|:" if state.repeat=>return Err(self.err("E206","Ritornello annidato")),
 ":|" if !state.repeat=>return Err(self.err("E206","Manca |:")),
 "|:"=>state.repeat=true,":|"=>state.repeat=false,_=>{}
 }

 if total!=meter.reduce(){
 let a=total.0.checked_mul(meter.1).ok_or_else(||self.overflow())?;
 let b=total.1.checked_mul(meter.0).ok_or_else(||self.overflow())?;
 let delta=Time(a.abs_diff(b),total.1.checked_mul(meter.1).ok_or_else(||self.overflow())?).reduce();
 let (code,verb)=if a<b{("E201","Aggiungi")}else{("E202","Rimuovi")};
 return Err(self.err(code,format!("Durata trovata {total}, attesa {meter}. {verb} {delta} prima della stanghetta.")))
 }
 Ok(Measure{meter,minor,fifths:fifths+if doc.concert {ins.fifths()}else{0},events,bar:self.take().into()})
 }
 pub(super) fn overflow(&self)->Error{self.err("E101","Durata fuori dai limiti numerici")}
 fn duration(&mut self,unit:Time)->Result<Time>{
 if self.tok().gap{return Ok(unit)}
 let number=self.tok().kind==Kind::Number;
 let n=if number{self.int()?}else{1};
 let d=if !self.tok().gap&&self.eat("/"){
 if !number&&(self.tok().gap||self.tok().kind!=Kind::Number){2}
 else{self.tight()?;self.int()?}
 }else{1};
 unit.scale(n,d).ok_or_else(||self.overflow())
 }
 fn note(&mut self,state:&mut State,fifths:i32)->Result<Pitch>{
 let explicit=match self.s(){"^^"=>Some(2),"^"=>Some(1),"="=>Some(0),"_"=>Some(-1),"__"=>Some(-2),_=>None};
 if explicit.is_some(){self.take();self.tight()?}
 if self.tok().kind!=Kind::Note{return Err(self.err("E100",format!("Nota attesa, trovato {:?}",self.s())))}
 let ch=self.take().as_bytes()[0];
 let step=(ch.to_ascii_uppercase()-b'A'+5)%7;
 let mut octave=if ch.is_ascii_uppercase(){4}else{5};
 if matches!(self.s(),","|"'")&&!self.tok().gap{
 let mark=self.s();
 while !self.tok().gap&&self.eat(mark){octave+=if mark==","{-1}else{1};}
 }
 let k=(step,octave);
 let alter=if let Some(value)=explicit{state.acc.insert(k,value);value}
 else if let Some(p)=state.tied.iter().find(|p|(p.step,p.octave)==k){p.alter}
 else{state.acc.get(&k).copied().unwrap_or_else(||pitch::signature(step,fifths))};
 Ok(Pitch{step,octave,alter})
 }
 fn notes(&mut self,state:&mut State,fifths:i32)->Result<Vec<Pitch>>{
 if self.eat("z") || self.eat("x"){return Ok(vec![])}
 if !self.eat("["){return Ok(vec![self.note(state,fifths)?])}
 let mut notes=vec![];let mut used=HashSet::new();
 loop{
 self.tight()?;
 if self.eat("]"){break}
 if self.tok().kind==Kind::Number||self.s()=="/"{return Err(self.err("E102","Scrivi la durata dopo ]"))}
 let note=self.note(state,fifths)?;
 if !used.insert((note.step,note.octave)){return Err(self.err("E102","Nota duplicata nell'accordo"))}
 notes.push(note);
 }
 if notes.len()<2{return Err(self.err("E102","Accordo con meno di due note"))}
 Ok(notes)
 }
 fn event(&mut self,state:&mut State,start:Time,doc:&Document,ins:Instrument,fifths:i32)->Result<Event>{
 let pos=self.tok().pos;
 let mut timed:Vec<(Time,Directive)>=vec![];let mut directives=vec![];let mut change=None;let mut grace=None;let mut ornament=None;let mut tremolo=false;let mut spacer=false;
 let incoming_gliss=state.gliss;
 state.gliss=false;
 let mut pedal_change=false;
 let mut octave_change=false;
 let mut slur_start=false;let mut dynamic=false;let mut technique=false;
 let mut open=false;let mut close=false;let mut seen=HashSet::new();
 loop{
 let token=self.tok();
 if !matches!(token.raw,"("|"(3"|"(5"|"(7") && !matches!(token.kind,Kind::Directive|Kind::String){break}
 let (s,short)=signs::prefix(token)?;
 if !matches!(s,"@at"|"(3"|"(5"|"(7") && !seen.insert(s){return Err(self.err("E100","Prefisso duplicato"))}
 let quoted = (token.kind==Kind::String).then(|| self.string()).transpose()?;
 if quoted.is_none() {self.take();}
 match s{
 "("=>{if state.slur{return Err(self.err("E207","Legatura annidata"))}state.slur=true;slur_start=true},
 "(3"|"(5"|"(7"=>{if state.groups.len()>=8 {return Err(self.err("E203","Massimo otto livelli di gruppi irregolari"))}
    if let Some(parent)=state.groups.last_mut() {parent.nested=true;}
    state.groups.push(Group{n:s.as_bytes()[1]-b'0', slots:0, leaves:0, nested:false});},
 _=>{
 let name=&s[1..];let mut argument=None;
 if let Some(code)=signs::ornament_code(name) {
    if ornament.replace(code).is_some(){return Err(self.err("E207","Abbellimenti sovrapposti"))}
    technique=true;
    continue
 }
 match name{
 "at"=>{
  self.tight()?;self.need("(")?;
  let t=fraction(&self.string()?).filter(|t|t.0<=t.1).ok_or_else(||self.err("E205","Frazione non valida"))?;
  self.need(",")?;let action=self.string()?;self.need(")")?;
  if !matches!(action.as_str(),"dim"|"cresc"|"end") ||
     timed.last().is_some_and(|(v,_)|v.0*t.1>t.0*v.1) {return Err(self.err("E205","Forcella temporizzata non valida"))}
  timed.push((t,Directive{name:action,argument:None}));continue
 },
 "sf"|"fz"|"ppp"|"pp"|"p"|"mp"|"mf"|"f"|"ff"|"fff"=>{if dynamic{return Err(self.err("E205","Dinamiche simultanee"))}dynamic=true},
 "cresc"|"dim"=>{if open{return Err(self.err("E205","Forcelle simultanee"))}open=true},
 "end"=>close=true,
 "grace"=>{
  if !state.tied.is_empty(){return Err(self.err("E207","Acciaccatura su arrivo di legatura di valore"))}
  self.tight()?;self.need("(")?;self.tight()?;
  let explicit=matches!(self.s(),"^^"|"^"|"="|"_"|"__");
  let mut local=State{acc:state.acc.clone(),..State::default()};
  let note=self.note(&mut local,fifths)?;
  self.tight()?;self.need(")")?;
  let pitch=if doc.concert {note.transpose(ins,1)}else{note};
  if !(-2..=2).contains(&pitch.alter){return Err(self.err("E207","Alterazione acciaccatura fuori intervallo"))}
  grace=Some((pitch,explicit.then(||[0xe264,0xe260,0xe261,0xe262,0xe263][(pitch.alter+2) as usize])));
  technique=true;
 },
 "cross"=>{
    if let Some(size)=short {argument=Some(size.into());}
    else if !self.tok().gap && self.s()=="(" && self.tokens.get(self.i+1).is_some_and(|t|t.kind==Kind::String) {
       argument=Some(self.sign_argument(None)?);
    }
 },
 "skip"=>{spacer=true;continue},
 "tremolo"=>{
  tremolo=true;technique=true;
  if short.is_none() && (self.tok().gap||self.s()!="(" || self.tokens.get(self.i+1).is_none_or(|t|t.kind!=Kind::String)){continue}
  let strokes=self.sign_argument(short)?;
  if !matches!(strokes.as_str(),"1"|"2"|"3"){return Err(self.err("E209","Tremolo da uno a tre tratti"))}
  argument=Some(strokes);
 },
 "arpeggio"=>technique=true,
 "gliss"=>{technique=true;state.gliss=true;},
 "trillstart"|"trillend"=>{
  let starting=name=="trillstart";
  if state.trill==starting || (seen.contains("@trillstart")&&seen.contains("@trillend")){
   return Err(self.err("E209","Controlla la coppia @trillstart e @trillend"))
  }
  technique|=starting;
  state.trill=starting;
 },
 "pedal"|"release"|"repedal"=>{
  if pedal_change || (name=="pedal")==state.pedal {
   return Err(self.err("E209","Controlla la sequenza @pedal, @repedal e @release"))
  }
  pedal_change=true;state.pedal=name!="release";
 },
 "ottava"|"loco"=>{
  if octave_change || !state.tied.is_empty() || (name=="ottava")==(state.octave!=0) {
   return Err(self.err("E209","Cambio d’ottava non valido o su una legatura di valore"))
  }
  octave_change=true;
  if name=="loco"{state.octave=0;}
  else {
   let sign=self.sign_argument(short)?;
   state.octave=match sign.as_str(){
    "8va"=>1,"8vb"=>-1,"15ma"=>2,"15mb"=>-2,
    _=>return Err(self.err("E209","Ottava ammessa 8va, 8vb, 15ma o 15mb"))
   };
   argument=Some(sign);
  }
 },
 "finger"=>{
  technique=true;
  argument=Some(self.fingering(short)?);
 },
 "lyric"|"chord"=>{
  technique|=name=="lyric";
  let text=match quoted {Some(text)=>text, None=>self.sign_argument(None)?};
  if !valid_label(name, &text) {
    return Err(self.err("E209","Sillaba o sigla non valida"))
  }
  argument=Some(text);
 },
 "clef"=>{
 self.tight()?;self.need("(")?;self.tight()?;
 change=Some(Clef::read(&self.string()?).ok_or_else(||self.err("E303","Chiave sconosciuta"))?);
 self.tight()?;self.need(")")?;
 },
 "text"|"multiphonic"=>{
 technique|=name=="multiphonic";
 self.tight()?;self.need("(")?;self.tight()?;argument=Some(self.string()?);self.tight()?;self.need(")")?;
 },
 "slap"|"frullato"|"subtone"=>technique=true,
 _=>return Err(Error::new(token.pos,"E100",format!("Direttiva sconosciuta: {s}")))
 }
 if !matches!(name,"clef"|"grace") {directives.push(Directive{name:name.into(),argument});}
 }
 }
 self.lines();
 }
 if close&&!state.hairpin{return Err(self.err("E205","Nessuna forcella aperta"))}
 if close||dynamic{state.hairpin=false}
 if open{if state.hairpin{return Err(self.err("E205","Forcella già aperta"))}state.hairpin=true}
 for (_,d) in &timed {
  let opening=d.name!="end";
  if opening==state.hairpin{return Err(self.err("E205","Sequenza di forcelle temporizzate non valida"))}
  state.hairpin=opening;
 }
 let staccato=self.eat(".");if staccato{self.tight()?}
 if self.s()=="x" {spacer=true;}
 let notes=self.notes(state,fifths)?;
 if seen.contains("@arpeggio") && notes.len()<2{return Err(self.err("E209","L’arpeggio richiede un accordo"))}
 if seen.contains("@trillstart") && ornament==Some(0xe566) {return Err(self.err("E209","Trillo duplicato"))}
 if (incoming_gliss||state.gliss) && notes.len()!=1 {return Err(self.err("E209","Il glissando richiede due note singole"))}
 if let Some(fingers)=directives.iter().find(|d|d.name=="finger").and_then(|d|d.argument.as_deref()){
  if fingers.split(',').count()>notes.len(){return Err(self.err("E209","Più diteggiature che note"))}
 }
 if notes.is_empty()&&(state.slur||technique||staccato){return Err(self.err("E207","Articolazione, tecnica o legatura su pausa"))}
 if spacer && (!notes.is_empty() || !state.groups.is_empty() || change.is_some() || directives.iter().any(|d|d.name!="cross")){
  return Err(self.err("E207","@skip richiede una pausa semplice"))
 }
 let nominal=self.duration(doc.unit)?;
 if tremolo && !matches!(nominal,Time(1,2)|Time(1,4)|Time(3,8)|Time(3,4)){
  return Err(self.err("E207","Tremolo su minima o semiminima, anche puntata"))
 }
 let (triplet,tuplet,duration)=(0,0,nominal);
 let tie=!self.tok().gap&&self.eat("-");
 if tie&&state.gliss{return Err(self.err("E209","Glissando e legatura di valore sullo stesso attacco"))}
 if tie&&notes.is_empty(){return Err(self.err("E204","Pausa legata"))}
 if !state.tied.is_empty(){
 let mut sorted=notes.clone();sorted.sort_unstable();
 if state.tied!=sorted{return Err(Error::new(pos,"E204","Altezze diverse nella legatura di valore"))}
 state.tied.clear();
 }
 if tie{state.tied=notes.clone();state.tied.sort_unstable()}
 self.lines();
 let slur_end=self.eat(")");
 if slur_end{if !state.slur||slur_start{return Err(self.err("E207","Legatura di espressione non valida"))}state.slur=false}
 let other=notes.iter().map(|p|p.transpose(ins,if doc.concert{1}else{-1})).collect();
 let(mut written,mut sounding)=if doc.concert{(other,notes)}else{(notes,other)};
 // Preserve input semantics: concert names the sounding pitch, written the
 // staff position. The octave bracket changes only the other representation.
 if state.octave!=0 {
  if doc.concert {
   for p in &mut written {p.octave-=state.octave;}
   if let Some((p,_))=&mut grace{p.octave-=state.octave;}
  } else {
   for p in &mut sounding {p.octave+=state.octave;}
  }
 }
 Ok(Event{verses:0,cross:None,nested:Vec::new(),timed,grace,spacer,ornament,tremolo,tuplet,change,clef:Clef::Treble,voice:Voice::Single,pos,start,duration,nominal,written,sounding,directives,staccato,tie,slur_start,slur_end,triplet,beam_previous:false})
 }
}
