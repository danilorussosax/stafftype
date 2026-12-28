//! Stafftype 1.0. Times are fractions of a whole note, before repeat expansion.
pub mod svg;
pub mod pdf;
mod lexer;
mod parser;
mod compact;
mod pitch;
mod edition;
pub use lexer::{lex,Token,Kind};
pub use compact::parse;
pub use pitch::{Pitch,Instrument};
use std::{fmt,collections::BTreeMap};

#[derive(Debug,Clone,Copy,PartialEq,Eq)]
pub struct Pos {pub line:usize,pub column:usize,pub byte:usize}
#[derive(Debug,Clone)]
pub struct Error {
 pub code:&'static str,pub pos:Pos,pub message:String,pub part:Option<String>,pub measure:usize
}
impl Error {
 fn new(pos:Pos,code:&'static str,msg:impl Into<String>)->Self{
 Self{code,pos,message:msg.into(),part:None,measure:0}
 }
}
impl fmt::Display for Error{
 fn fmt(&self,f:&mut fmt::Formatter)->fmt::Result{
 write!(f,"{} · riga {}, colonna {}",self.code,self.pos.line,self.pos.column)?;
 if let Some(id)=&self.part {write!(f," · parte {id} · battuta {}",self.measure)?;}
 write!(f,"\n{}",self.message)
 }
}
impl std::error::Error for Error{}
type Result<T>=std::result::Result<T,Error>;

#[derive(Debug,Copy,Clone,PartialEq,Eq)]
pub struct Time(pub u128,pub u128);
fn gcd(mut a:u128,mut b:u128)->u128{while b!=0{(a,b)=(b,a%b);}a}
impl Time{
 fn reduce(self)->Self{let g=gcd(self.0,self.1);Self(self.0/g,self.1/g)}
 fn scale(self,n:u128,d:u128)->Option<Self>{
 let a=gcd(self.0,d);let b=gcd(n,self.1);
 Some(Self((self.0/a).checked_mul(n/b)?,(self.1/b).checked_mul(d/a)?).reduce())
 }
 fn sum(self,r:Self)->Option<Self>{
 let k=gcd(self.1,r.1);
 let a=self.0.checked_mul(r.1/k)?;
 let b=r.0.checked_mul(self.1/k)?;
 Some(Self(a.checked_add(b)?,self.1.checked_mul(r.1/k)?).reduce())
 }
}
impl fmt::Display for Time{
 fn fmt(&self,f:&mut fmt::Formatter)->fmt::Result{write!(f,"{}/{}",self.0,self.1)}
}
#[derive(Debug,Clone,Copy,PartialEq,Eq,Default)]
pub enum Clef { #[default] Treble, Bass, Alto, Tenor }
impl Clef {
 pub fn name(self)->&'static str {
  match self {Self::Treble=>"treble",Self::Bass=>"bass",Self::Alto=>"alto",Self::Tenor=>"tenor"}
 }
 pub(crate) fn read(s:&str)->Option<Self>{
  [Self::Treble,Self::Bass,Self::Alto,Self::Tenor].into_iter().find(|c|c.name()==s)
 }
 /// Staff spaces below the top line, for a written (not sounding) pitch.
 pub fn row(self,p:Pitch)->f64 {
  let top=match self {Self::Treble=>38,Self::Bass=>26,Self::Alto=>32,Self::Tenor=>30};
  (top-(p.octave*7+i32::from(p.step))) as f64/2.
 }
}
#[derive(Debug,Clone,Copy,PartialEq,Eq,Default)]
pub enum Voice { #[default] Single, Upper, Lower, Third, Fourth }
impl Voice {
 pub fn primary(self)->bool {matches!(self,Self::Single|Self::Upper)}
 pub fn up(self)->bool {matches!(self,Self::Upper|Self::Third)}
}
impl Document {
 /// Physical dimensions shared by the SVG and PDF backends.
 pub fn paper_mm(&self)->(f64,f64) {
  let dim=|k:&str|self.style.get(k)?.strip_suffix("mm")?.parse::<f64>().ok();
  if let (Some(w),Some(h))=(dim("page-width"),dim("page-height")) {return (w,h);}
  match self.style["page"].as_str(){
   "A3"=>(297.,420.), "A5"=>(148.,210.), "B4"=>(250.,353.),
   "Letter"=>(215.9,279.4), "Legal"=>(215.9,355.6), _=>(210.,297.)
  }
 }
 pub fn staff_end(&self,start:usize)->usize {
  start+1+self.parts[start+1..].iter().take_while(|p|!p.voice.primary()).count()
 }
}
#[derive(Debug,Clone)]
pub struct StaffGroup {
 pub brace:bool,pub depth:usize,
 pub name:String,
 /// Half-open range into Document.parts, including secondary voices.
 pub start:usize,pub end:usize
}
#[derive(Debug,Clone)]
pub struct Document{
 pub fields:BTreeMap<String,String>, pub style:BTreeMap<String,String>,
 pub meter:Time,pub unit:Time,pub tempo:u32,pub concert:bool,pub fifths:i32,pub parts:Vec<Part>,pub groups:Vec<StaffGroup>
}
#[derive(Debug,Clone)]
pub struct Part{
 pub clef:Clef,pub voice:Voice,
 pub id:String,pub instrument:Instrument,pub initial_repeat:bool,pub measures:Vec<Measure>,
 pub written_fifths:i32,pub concert_fifths:i32
}
#[derive(Debug,Clone)]
pub struct Measure{pub meter:Time,pub fifths:i32,pub minor:bool,pub events:Vec<Event>,pub bar:String}
#[derive(Debug,Clone,PartialEq)]
pub struct Event{
 /// Closed nested groups in inside-out order (numeral, number of printed events).
 pub nested: Vec<(u8,usize)>,
 /// Count includes verse slots intentionally skipped with *.
 pub verses: u8,
 /// Shared beam start byte and stem direction, resolved across a brace.
 pub cross: Option<(usize,bool)>,
 pub spacer:bool,
 pub change:Option<Clef>,
 pub clef:Clef,pub voice:Voice,
 pub pos:Pos,pub start:Time,pub duration:Time,pub nominal:Time,
 /// Empty for a rest, multiple pitches for a chord.
 pub written:Vec<Pitch>,pub sounding:Vec<Pitch>,
 /// Hairpin changes at fractions of the event, independent of the attack.
 pub timed:Vec<(Time,Directive)>,
 pub directives:Vec<Directive>,pub staccato:bool,pub tie:bool,pub slur_start:bool,pub slur_end:bool,
 /// Written acciaccatura and optional explicit SMuFL accidental.
 pub grace:Option<(Pitch,Option<u32>)>,
 pub ornament:Option<u32>,pub tremolo:bool,pub tuplet:u8,
 /// Position in a tuplet, zero otherwise (historical field name).
 pub triplet:u8,pub beam_previous:bool
}
#[derive(Debug,Clone,PartialEq)]
pub struct Directive{pub name:String,pub argument:Option<String>}
