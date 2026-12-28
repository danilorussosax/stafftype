use std::{env,fs,io::{self,Read,Write},process::ExitCode};
fn run()->Result<(),Box<dyn std::error::Error>>{
 let mut args=env::args().skip(1);
 let mut mode=String::new();
 let mut part=None;
 let mut directory=None;
 let mut reduce=false;
 let mut profile=None;
 let mut path=String::new();
 while let Some(arg)=args.next() {
    match arg.as_str(){
        "--profile" if profile.is_none()=>{
            let name=args.next().ok_or("Profilo mancante")?;
            profile=Some(stafftype::svg::Edition::parse(&name).ok_or("Scegli print, screen, historical o vintage")?);
        },
        "--help"|"-h"=>{println!("Stafftype {}\nUso: stafftype [--pdf | --svg | --typst | --events | --list-parts | --parts-dir CARTELLA | --dump] [--profile print|screen|historical|vintage] [--part nome] [--reduce] file.stf\nUsa - per leggere da stdin. L’output va su stdout.",env!("CARGO_PKG_VERSION"));return Ok(())},
        "--version"=>{println!("Stafftype {}",env!("CARGO_PKG_VERSION"));return Ok(())},
        "--pdf"|"--svg"|"--typst"|"--list-parts"|"--events"|"--dump" if mode.is_empty()=>mode=arg,
        "--parts-dir" if mode.is_empty()=>{
            directory=Some(args.next().ok_or("Cartella mancante")?);
            mode=arg;
        },
        "--part" if part.is_none()=>part=Some(args.next().ok_or("Nome parte mancante")?),
        "--reduce" if !reduce=>reduce=true,
        _ if path.is_empty() && !arg.starts_with("--")=>path=arg,
        _=>return Err(format!("Argomento inatteso: {arg}").into())
    }
 }
 if path.is_empty(){return Err("Uso: stafftype [--dump | --events | --svg | --pdf | --typst] [--part nome] [--reduce] <file.stf | ->".into())}
 let source=if path=="-"{let mut s=String::new();io::stdin().read_to_string(&mut s)?;s}else{fs::read_to_string(path)?};
 if mode=="--typst" && profile.is_none() && part.is_none() && !reduce {
    print!("{}",stafftype::pdf::example(&source)?);
    return Ok(());
 }
 let mut doc=stafftype::parse(&source)?;
 if let Some(ed)=profile {doc.style.insert("music-font".into(),ed.family().into());}
 if let Some(dir)=directory {
    if part.is_some() || reduce {return Err("Esporta tutte le parti senza --part o --reduce".into());}
    return export_parts(&doc,std::path::Path::new(&dir));
 }
 if let Some(id)=part {doc=doc.extract(&id)?;}
 if reduce {doc=doc.reduction()?;}
 match mode.as_str(){
    "--list-parts"=>for id in doc.player_ids(){println!("{id}");},
    "--pdf"=>io::stdout().write_all(&stafftype::pdf::render(&doc)?)?,
    "--typst"=>print!("{}",stafftype::pdf::module(&doc)?),
    "--svg"=>println!("{}",stafftype::svg::render(&doc)?),
    "--events"=>for part in &doc.parts {
        for (i,m) in part.measures.iter().enumerate() {
            for e in &m.events {
                let pitches=if e.written.is_empty() {String::from("z")} else {
                    e.written.iter().map(|p|format!("{}:{}:{}",b"CDEFGAB"[p.step as usize] as char,p.octave,p.alter))
                        .collect::<Vec<_>>().join(",")
                };
                println!("{} {} {} {}/{} {} {} {} {} {}",part.id,i+1,pitches,e.duration.0,e.duration.1,
                    e.tie as u8,e.slur_start as u8,e.slur_end as u8,e.staccato as u8,e.beam_previous as u8);
            }
        }
    },
    "--dump"=>println!("{doc:#?}"),
    _=>for part in doc.parts{
        let count:usize=part.measures.iter().map(|m|m.events.len()).sum();
        println!("{} · battute: {} · eventi: {count}",part.id,part.measures.len());
    }
 }
 Ok(())
}
fn main()->ExitCode{
 match run(){Ok(())=>ExitCode::SUCCESS,Err(e)=>{eprintln!("{e}");ExitCode::FAILURE}}
}

fn export_parts(doc:&stafftype::Document, dir:&std::path::Path)->Result<(),Box<dyn std::error::Error>> {
    if dir.try_exists()? {return Err("Scegli una nuova cartella per le parti".into());}
    // Complete engraving before publishing any files. Numbering also prevents
    // case-insensitive collisions between similar staff names.
    let mut files=Vec::new();
    for id in doc.player_ids() {
        let pdf=stafftype::pdf::render(&doc.extract(id)?)?;
        let label=id.replace(['/', '\\', ':'], "_");
        files.push((dir.join(format!("{:02}-{label}.pdf",files.len()+1)),pdf));
    }
    fs::create_dir(dir)?;
    let mut made=Vec::new();
    for (path,pdf) in files {
        let result=fs::File::create_new(&path).and_then(|mut f|{
            made.push(path);
            f.write_all(&pdf)
        });
        if let Err(error)=result {
            for path in made {let _=fs::remove_file(path);}
            let _=fs::remove_dir(dir);
            return Err(error.into());
        }
    }
    Ok(())
}
