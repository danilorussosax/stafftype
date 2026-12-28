#[derive(Debug,Clone,Copy,PartialEq,Eq)]
pub enum Instrument{Concert,Soprano,Alto,Tenor,Baritone,Clarinet,Trumpet,Horn,Piccolo,Contrabass}
impl Instrument{
 pub(crate) fn read(s:&str)->Option<Self>{
 Some(match s{"clarinet"=>Self::Clarinet,"trumpet"=>Self::Trumpet,"horn"=>Self::Horn,"piccolo"=>Self::Piccolo,"contrabass"=>Self::Contrabass,"concert"=>Self::Concert,"soprano"=>Self::Soprano,"alto"=>Self::Alto,"tenor"=>Self::Tenor,"baritone"=>Self::Baritone,_=>return None})
 }
 fn interval(self)->(i32,i32){match self{
 Self::Concert=>(0,0),Self::Soprano|Self::Clarinet|Self::Trumpet=>(1,2),Self::Horn=>(4,7),Self::Piccolo=>(-7,-12),Self::Contrabass=>(7,12),Self::Alto=>(5,9),Self::Tenor=>(8,14),Self::Baritone=>(12,21)
 }}
 pub(crate) fn fifths(self)->i32{match self{Self::Concert|Self::Piccolo|Self::Contrabass=>0,Self::Horn=>1,Self::Soprano|Self::Tenor|Self::Clarinet|Self::Trumpet=>2,_=>3}}
}
#[derive(Debug,Clone,Copy,PartialEq,Eq,PartialOrd,Ord)]
pub struct Pitch{pub step:u8,pub octave:i32,pub alter:i32}
impl Pitch{
 // Preserve the diatonic spelling, including enharmonic distinctions.
 pub(crate) fn transpose(self,i:Instrument,dir:i32)->Self{
 let (steps,semitones)=i.interval();
 let index=self.step as i32+dir*steps;
 let shift=index.div_euclid(7);
 let step=index.rem_euclid(7) as u8;
 let offsets=[0,2,4,5,7,9,11];
 Self{step,octave:self.octave+shift,alter:self.alter+offsets[self.step as usize]+dir*semitones-12*shift-offsets[step as usize]}
 }
}
pub(crate) fn key(s:&str)->Option<i32>{
 let (root,minor)=s.strip_suffix('m').map_or((s,0),|v|(v,3));
 let (base,delta)=if let Some(v)=root.strip_suffix('b'){(v,-7)}else if let Some(v)=root.strip_suffix('#'){(v,7)}else{(root,0)};
 if base.len()!=1{return None}
 let n="FCGDAEB".find(base)? as i32-1+delta-minor;
 (n.abs()<=7).then_some(n)
}
pub(crate) fn signature(step:u8,fifths:i32)->i32{
 let order=if fifths>0{[3,0,4,1,5,2,6]}else{[6,2,5,1,4,0,3]};
 if order[..fifths.unsigned_abs() as usize].contains(&step){fifths.signum()}else{0}
}
