use crate::{Pos,Result,Error};
#[derive(Debug,Clone,Copy,PartialEq,Eq)]
pub enum Kind{Word,Number,String,Bar,Directive,Note,Symbol,Eol,Eof}
#[derive(Debug,Clone,Copy)]
pub struct Token<'a>{pub kind:Kind,pub raw:&'a str,pub pos:Pos,pub gap:bool}
#[derive(PartialEq)]
enum Mode{Top,Field,Style,ScoreStart,Score,Music,Voice}
pub fn lex(src:&str)->Result<Vec<Token<'_>>>{
 use Mode::*;
 let mut mode=Top;
 let mut group_header=false;
 let mut item_start=false;
 let mut tokens=Vec::new();
 let mut pos=Pos{line:1,column:1,byte:0};
 let mut gap=false;
 while pos.byte<src.len(){
 let rest=&src[pos.byte..];
 let c=rest.as_bytes()[0];
 if c==b'%'{
 let n=rest.find(['\r','\n']).unwrap_or(rest.len());
 pos.column+=rest[..n].chars().count();pos.byte+=n;gap=true;continue
 }
 if matches!(c,b' '|b'\t'){pos.byte+=1;pos.column+=1;gap=true;continue}
 if mode==Top && !matches!(c,b'\r'|b'\n'){
 let word=rest.split(|x:char|!x.is_ascii_alphabetic()).next().unwrap();
 mode=match word{"title"|"composer"|"key"|"instrument"|"unit"|"meter"|"pitch"|"tempo"|"clef"=>Field,"score"=>ScoreStart,"style"=>Style,_=>Music};
 }
 let music=matches!(mode,Voice|Music);
 let (kind,n)=match c{
 b'\r'|b'\n'=>{if mode==Field{mode=Top};(Kind::Eol,if rest.starts_with("\r\n"){2}else{1})},
 b'"'=>{
 let mut end=None;let mut chars=rest.char_indices().skip(1);
 while let Some((i,ch))=chars.next(){
 match ch{'"'=>{end=Some(i+1);break},'\r'|'\n'=>break,'\\'=>{
 if !matches!(chars.next(),Some((_, '\\'|'"'))){return Err(Error::new(pos,"E001","Escape non valido"))}
 },_=>{}}
 }
 (Kind::String,end.ok_or_else(||Error::new(pos,"E001","Stringa non chiusa"))?)
 },
 b'0'..=b'9'=>(Kind::Number,rest.bytes().take_while(u8::is_ascii_digit).count()),
 b'!' if music => {
    let end = rest[1..].find(['!', '%', '\r', '\n']);
    match end {
        Some(i) if rest.as_bytes()[1+i] == b'!' => (Kind::Directive, i+2),
        _ => return Err(Error::new(pos, "E001", "Chiudi il segno con !")),
    }
 },
 b'@'=>(Kind::Directive,1+rest.bytes().skip(1).take_while(u8::is_ascii_alphabetic).count()),
 _ if ["|:","||","|]",":|"].iter().any(|b|rest.starts_with(b))=>(Kind::Bar,2),
 b'|'=>(Kind::Bar,1),
 _ if rest.starts_with("(3")||rest.starts_with("(5")||rest.starts_with("(7")||rest.starts_with("^^")||rest.starts_with("__")=>(Kind::Symbol,2),
 b'A'..=b'G'|b'a'..=b'g' if music=>(Kind::Note,1),
 _ if !music && c.is_ascii_alphabetic()=>{
 (Kind::Word,rest.bytes().take_while(|x|x.is_ascii_alphanumeric()||*x==b'_'||(*x==b'-'&&mode==Style)).count())
 },
 b'{' if mode==ScoreStart=>{mode=Score;(Kind::Symbol,1)},
 b'{' if mode==Score && group_header=>{group_header=false;(Kind::Symbol,1)},
 b'{' if mode==Score=>{mode=Voice;(Kind::Symbol,1)},
 b'}' if mode==Voice=>{mode=Score;(Kind::Symbol,1)},
 b'}' if mode==Style=>{mode=Top;(Kind::Symbol,1)},
 _=>(Kind::Symbol,rest.chars().next().unwrap().len_utf8())
 };
 let raw=&rest[..n];
 if mode==Score && kind!=Kind::Eol {
  if item_start && matches!(raw,"group"|"brace") {group_header=true;}
  item_start=matches!(raw,"{"|"}");
 }
 tokens.push(Token{kind,raw,pos,gap});
 if kind==Kind::Eol{pos.line+=1;pos.column=1;}else{pos.column+=raw.chars().count()}
 pos.byte+=n;gap=kind==Kind::Eol;
 }
 tokens.push(Token{kind:Kind::Eof,raw:"",pos,gap});
 Ok(tokens)
}
