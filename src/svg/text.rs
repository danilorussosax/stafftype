//! Advances and pair corrections in 1/1000 em. No runtime font installation
//! is needed for layout. Keep the actual SVG text selectable.
use std::collections::HashMap;
use std::sync::LazyLock;

pub(super) const LABEL_SIZE:f64=1.6;

type Metrics=HashMap<u64,f64>;

fn table(data:&str)->Metrics {
    data.lines().map(|line| {
        let (key,value)=line.split_once('\t').unwrap();
        (key.parse().unwrap(),value.parse().unwrap())
    }).collect()
}

struct Face {
    pack:super::subset::Pack,
    outlines:HashMap<char,&'static str>,
    widths:Metrics,
}

impl Face {
    fn new(woff:&'static [u8], data:&'static str, mut widths:Metrics)->Self {
        let mut outlines=HashMap::new();
        for row in data.lines() {
            let mut fields=row.splitn(3,'\t');
            let code=fields.next().unwrap().parse::<u32>().unwrap();
            let advance=fields.next().unwrap().parse::<f64>().unwrap();
            widths.entry(code.into()).or_insert(advance);
            outlines.insert(char::from_u32(code).unwrap(),fields.next().unwrap());
        }
        Self{pack:super::subset::Pack::new(woff),outlines,widths}
    }
}

macro_rules! face {
    ($name:literal,$style:literal,$kind:literal) => {
        Face::new(include_bytes!(concat!("../../assets/fonts/",$name,"-",$style,".pack")),
                  include_str!(concat!("../../assets/fonts/",$name,"-",$style,".tsv")),
                  table(include_str!(concat!("../../assets/",$name,"-",$kind,".tsv"))))
    };
}

macro_rules! family {
    ($id:ident, $name:literal) => {
        static $id:LazyLock<Font>=LazyLock::new(||Font {
            regular:face!($name,"Regular","normal"),
            italic:face!($name,"Italic","italic"),
        });
    };
}

family!(LIBERTINUS,"Libertinus");
family!(ACADEMICO,"Academico");
family!(CRIMSON,"Crimson");

pub(super) struct Font {
    regular:Face,
    italic:Face,
}

pub(super) fn font(name:&str)->&'static Font {
    match name {
        "Academico"=>&ACADEMICO,
        "Crimson Pro"=>&CRIMSON,
        _=>&LIBERTINUS,
    }
}

impl Font {
    fn face(&self, italic:bool)->&Face {
        if italic {&self.italic} else {&self.regular}
    }

    pub fn woff(&self, italic:bool, chars:std::collections::BTreeSet<u16>)->String {
        self.face(italic).pack.encode(&LIBERTINUS.regular.pack,chars)
    }

    pub fn outline(&self, ch:char, italic:bool)->Option<&'static str> {
        self.face(italic).outlines.get(&ch).copied()
            .or_else(|| LIBERTINUS.regular.outlines.get(&ch).copied())
    }

    // Use the same positions for measurement and for the vector layer.
    pub fn run(&self,s:&str,italic:bool,mut emit:impl FnMut(char,f64))->f64 {
        let table=&self.face(italic).widths;
        let mut last=0;
        let mut units=0.;
        for c in s.chars() {
            let c=if c=='\t' {' '}else{c};
            let code=c as u64;
            if last!=0 {units+=table.get(&(last<<21|code)).copied().unwrap_or(0.);}
            emit(c,units);
            units+=table.get(&code).or_else(||LIBERTINUS.regular.widths.get(&code)).copied().unwrap_or(650.);
            last=code;
        }
        units
    }

    pub fn width(&self, s:&str, size:f64, italic:bool)->f64 {
        self.run(s,italic,|_,_|{})*size/1000.
    }

    pub fn wrap(&self, text:&str, size:f64, limit:f64, italic:bool)->Vec<String> {
        if self.width(text,size,italic)<=limit {return vec![text.to_string()];}
        let mut lines=Vec::new();
        let mut line=String::new();
        for word in text.split_whitespace() {
            if !line.is_empty() {
                if self.width(&line,size,italic)+self.width(" ",size,italic)
                    +self.width(word,size,italic)>limit {
                    lines.push(std::mem::take(&mut line));
                } else {line.push(' ');}
            }
            line.push_str(word);
        }
        if !line.is_empty() {lines.push(line);}
        lines
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn proportional_advances_and_kerning() {
        let f=font("Libertinus Serif");
        assert_eq!(f.width("AV",1000.,false),1235.);
        assert_eq!(f.width("To",1000.,false),1038.);
        assert!(f.width("AV",1.,false)<f.width("A",1.,false)+f.width("V",1.,false));
        assert!(f.width("WWW",1.,false)>f.width("iii",1.,false)*2.);
        assert_ne!(f.width("Espressivo",1.,false),f.width("Espressivo",1.,true));
        assert_ne!(f.width("Espressivo",1.,false),font("Academico").width("Espressivo",1.,false));
    }
}
