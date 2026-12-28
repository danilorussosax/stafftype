//! Typst is a vector PDF backend. No score input is interpreted as Typst code.
use std::{io::Write,process::{Command,Stdio}};
use crate::Document;

pub fn render(doc:&Document)->Result<Vec<u8>,String> {
    let pages=crate::svg::pages(doc)?;
    let (w,h)=doc.paper_mm();
    let mut source=format!("#set page(width:{w}mm,height:{h}mm,margin:0mm)\n");
    for (i,page) in pages.iter().enumerate() {
        if i>0 {source.push_str("#pagebreak()\n");}
        let escaped=escape(page);
        source.push_str(&format!("#place(top+left,image(bytes(\"{escaped}\"),format:\"svg\",width:100%))\n"));
    }
    let mut child=Command::new("typst").args(["compile","--format","pdf","-","-"])
        .stdin(Stdio::piped()).stdout(Stdio::piped()).stderr(Stdio::piped())
        .spawn().map_err(|e|format!("Avvio di Typst fallito, verificare il PATH: {e}"))?;
    let mut input=child.stdin.take().unwrap();
    let writer=std::thread::spawn(move||input.write_all(source.as_bytes()));
    let output=child.wait_with_output().map_err(|e|e.to_string())?;
    let result=writer.join().map_err(|_|"Scrittura PDF interrotta")?;
    if !output.status.success() {return Err(String::from_utf8_lossy(&output.stderr).chars().take(1000).collect());}
    result.map_err(|e|e.to_string())?;
    Ok(output.stdout)
}

fn escape(page:&str)->String {
    page.replace('\\',"\\\\").replace('"',"\\\"").replace('\n',"\\n").replace('\r',"\\r")
}

/// A self-contained Typst import, usable even where the CLI is not installed.
pub fn module(doc:&Document)->Result<String,String> {
    let mut source=String::from("#let systems = (\n");
    for system in crate::svg::systems(doc)? {
        source.push_str(&format!("bytes(\"{}\"),\n",escape(&system)));
    }
    source.push_str(r#")
#let score(width: 100%, gap: 10mm) = {
  for (i, system) in systems.enumerate() {
    if i > 0 { v(gap, weak: true) }
    block(breakable: false, above: 0pt, below: 0pt, image(system, format: "svg", width: width))
  }
}
#let pages = (
"#);
    for page in crate::svg::pages(doc)? {
        source.push_str(&format!("image(bytes(\"{}\"),format:\"svg\",width:100%),\n",escape(&page)));
    }
    source.push_str(")\n");
    Ok(source)
}

/// Keep the printed example and its engraving in sync by parsing a single input.
pub fn example(source: &str) -> Result<String, String> {
    let doc = crate::parse(source).map_err(|e| e.to_string())?;
    let mut result = module(&doc)?;
    result.push_str(&format!("#let source = \"{}\"\n", escape(source)));
    Ok(result)
}
