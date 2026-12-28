//! Line-oriented shorthand. One parser owns all duration and pitch rules.
use std::collections::BTreeMap;
use crate::{Directive,Document,Error,Instrument,Pos,Result};

#[derive(Default)]
struct Expanded {
    source:String,
    origins:Vec<(usize,Pos,bool)>,
}

impl Expanded {
    fn push(&mut self, line:&str, pos:Pos) {
        self.append(line,pos,false);
    }

    fn append(&mut self, line:&str, pos:Pos, verbatim:bool) {
        self.origins.push((self.source.len(),pos,verbatim));
        self.source.push_str(line);
        self.source.push('\n');
    }

    fn original(&self,pos:Pos,eof:Pos)->Pos {
        let Some(&(line_start,start,verbatim))=self.origins.get(pos.line-1) else {return eof;};
        if !verbatim {return start;}
        Pos{line:start.line,column:start.column+pos.column-1,byte:start.byte+pos.byte-line_start}
    }
}

struct Staff<'a> {
    name:&'a str,
    options:Vec<&'a str>,
    pos:Pos,
    music:Vec<(&'a str,Pos)>,
}

impl Staff<'_> {
    fn declaration(&self)->Result<String> {
        let mut ins=if Instrument::read(self.name).is_some(){self.name}else{"concert"};
        let mut clef="";
        for option in &self.options {
            // "alto" and "tenor" name both a clef and a saxophone.
            let (field, value) = match option.split_once('=') {
                Some(pair) => pair,
                None if matches!(*option, "alto" | "tenor") => {
                    return Err(Error::new(self.pos, "E110", "Specifica clef= o instrument= per alto e tenor"));
                }
                None if crate::Clef::read(option).is_some() => ("clef", *option),
                None => ("instrument", *option),
            };
            match field {
                "clef" if crate::Clef::read(value).is_some() => clef = value,
                "instrument" if Instrument::read(value).is_some() => ins = value,
                "clef" => return Err(Error::new(self.pos, "E303", "Chiave sconosciuta")),
                "instrument" => return Err(Error::new(self.pos, "E301", "Strumento sconosciuto")),
                _ => return Err(Error::new(self.pos, "E110", "Usa clef= o instrument= dopo il nome")),
            }
        }
        let suffix=if clef.is_empty(){String::new()}else{format!(" clef {clef}")};
        Ok(format!("{ins} {}{suffix} {{",self.name))
    }
}

fn select_staff<'a>(staff: &mut Vec<Staff<'a>>, value: &'a str, pos: Pos) -> Result<usize> {
    let err=|message:&str|Error::new(pos,"E110",message);
    let mut fields=value.split('%').next().unwrap().split_whitespace();
    let name=fields.next().ok_or_else(||err("Nome della parte mancante"))?;
    if !name.starts_with(|c:char|c.is_ascii_alphabetic()) || !name.bytes().all(|b|b.is_ascii_alphanumeric()||b==b'_') {
        return Err(err("Usa un nome come Violino_1"));
    }
    let options:Vec<_>=fields.collect();
    if let Some(i)=staff.iter().position(|v|v.name==name) {
        if !options.is_empty() && staff[i].options!=options {return Err(err("Dichiarazioni V: discordanti"));}
        Ok(i)
    } else {
        let index=staff.len();
        staff.push(Staff{name,options,pos,music:Vec::new()});
        Ok(index)
    }
}

fn header(line:&str)->Option<(&str,&str)> {
    let (key,value)=line.trim_start().split_once(':')?;
    // C:| is a note before a closing repeat.
    if value.starts_with('|') || !matches!(key,"T"|"C"|"M"|"L"|"Q"|"K"|"V"|"S"|"P") {return None;}
    Some((key,value.trim()))
}

// A lyric row belongs to one source line, even when V: parts are interleaved.
struct Lyrics<'a> {
    pos: Pos,
    words: std::str::SplitWhitespace<'a>,
}

impl Lyrics<'_> {
    fn attach(&mut self, event: &mut crate::Event, verse: usize) -> Result<()> {
        if event.written.is_empty() { return Ok(()); }
        let word = self.words.next().ok_or_else(||
            Error::new(self.pos, "E111", "Manca una sillaba. Usa * per saltare una nota"))?;
        if verse>0 {event.verses=(verse+1) as u8;}
        if word == "*" {return Ok(());}
        let name=if verse==0 {"lyric".to_owned()}else{format!("lyric{}",verse+1)};
        if !crate::parser::valid_label("lyric", word)
            || event.directives.iter().any(|d| d.name == name) {
            return Err(Error::new(self.pos, "E111", "Sillaba non valida o duplicata"));
        }
        event.directives.push(Directive { name, argument: Some(word.into()) });
        Ok(())
    }
}

pub fn parse(input:&str)->Result<Document> {
    let first=input.lines().find(|line|!line.trim().is_empty() && !line.trim_start().starts_with('%'));
    if first.and_then(header).is_none() {return crate::parser::parse(input, false);}
    let mut expanded=Expanded::default();
    let mut staff:Vec<Staff>=Vec::new();
    let mut solo=Vec::new();
    let mut style=Vec::new();
    let mut piano=None;
    let mut selected=None;
    let mut lyrics=BTreeMap::new();
    let mut last_music=None;
    let mut byte=0;
    for (n,raw) in input.split_inclusive('\n').enumerate() {
        let line=raw.trim_end_matches(['\r','\n']);
        let pos=Pos{line:n+1,column:1,byte};
        byte+=raw.len();
        if line.trim().is_empty() || line.trim_start().starts_with('%') {continue;}
        if let Some(text)=line.trim_start().strip_prefix("w:") {
            let row=last_music.ok_or_else(||
                Error::new(pos,"E111","Scrivi w: dopo una riga di musica"))?;
            let text=text.split('%').next().unwrap().trim();
            if text.is_empty() {return Err(Error::new(pos,"E111","Riga di testo vuota"));}
            let verses=lyrics.entry(row).or_insert_with(Vec::new);
            if verses.len()>=16 {return Err(Error::new(pos,"E111","Massimo 16 strofe"));}
            verses.push(Lyrics{pos,words:text.split_whitespace()});
            continue;
        }
        let Some((key,value))=header(line) else {
            last_music=Some(pos.line);
            if let Some(i)=selected {
                let v:&mut Staff= &mut staff[i];
                v.music.push((line,pos));
            } else {solo.push((line,pos));}
            continue;
        };
        last_music=None;
        let err=|message:&str|Error::new(pos,"E110",message);
        if key=="V" {
            if !solo.is_empty() {return Err(err("Indica V: prima della musica a più parti"));}
            selected=Some(select_staff(&mut staff,value,pos)?);
            continue;
        }
        if selected.is_some() || !solo.is_empty() {return Err(err("Inserisci i campi prima delle parti"));}
        if key=="P" {
            if piano.is_some() || !value.starts_with(|c:char|c.is_ascii_alphabetic()) ||
                !value.chars().all(|c|c.is_ascii_alphanumeric() || c=='_') {
                return Err(err("Usa P: Piano una volta prima dei due righi"));
            }
            piano=Some((value,pos));
            continue;
        }
        let field=match key {
            "T"=>"title","C"=>"composer","M"=>"meter","L"=>"unit","Q"=>"tempo","K"=>"key",
            "S"=>{style.push((value,pos));continue;},_=>unreachable!(),
        };
        let value=if matches!(key,"T"|"C") {format!("{value:?}")}else{value.to_string()};
        expanded.push(&format!("{field} {value}"),pos);
    }
    let eof=Pos{line:input.lines().count()+1,column:1,byte:input.len()};
    if !staff.is_empty() {expanded.push("pitch concert",staff[0].pos);}
    if !style.is_empty() {
        expanded.push("style {",style[0].1);
        for (line,pos) in style {expanded.push(line,pos);}
        expanded.push("}",eof);
    }
    if let Some((_,pos))=piano && staff.len()!=2 {
        return Err(Error::new(pos,"E110","P: richiede due righi V:"));
    }
    if staff.is_empty() {
        for (line,pos) in solo {expanded.append(line,pos,true);}
    } else {
        expanded.push("score {",staff[0].pos);
        if let Some((name,pos))=piano {expanded.push(&format!("brace {name} {{"),pos);}
        for v in staff {
            expanded.push(&v.declaration()?,v.pos);
            for (line,pos) in v.music {expanded.append(line,pos,true);}
            expanded.push("}",v.pos);
        }
        if piano.is_some() {expanded.push("}",eof);}
        expanded.push("}",eof);
    }
    let mut doc=crate::parser::parse(&expanded.source, true).map_err(|mut e|{
        e.pos=expanded.original(e.pos,eof);
        e
    })?;
    for p in &mut doc.parts {
        for e in p.measures.iter_mut().flat_map(|m|&mut m.events) {
            e.pos=expanded.original(e.pos,eof);
            if let Some(rows)=lyrics.get_mut(&e.pos.line) {
                for (i,row) in rows.iter_mut().enumerate() { row.attach(e,i)?; }
            }
        }
    }
    for mut row in lyrics.into_values().flatten() {
        if row.words.next().is_some() {
            return Err(Error::new(row.pos,"E111","Più sillabe che note sulla riga"));
        }
    }
    Ok(doc)
}
