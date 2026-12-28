//! Engraving in staff-space units. The SVG is cropped vertically to its systems.
mod edition;
pub use edition::Edition;
use edition::Pen;
mod music;
mod beams;
mod cross;
mod tuplets;
mod notation;
mod pages;
mod editorial;
mod curve;
mod accidentals;
mod layout;
mod skyline;
mod elastic;
mod text;
mod subset;
use crate::{Clef,Document,Event,Time,Voice};
use std::collections::BTreeMap;
use std::fmt::Write;


struct Canvas {
    edition: Option<Edition>,
    pen: Pen,
    henle: bool,
    hn_curves: bool,
    center_marks: bool,
    studio: bool,
    classica: bool,
    font: &'static text::Font,
    body: String,
    profile: layout::Profile,
    bounds: BTreeMap<u32,[f64;4]>,
    letters: BTreeMap<(bool,char), &'static str>,
    missing: Option<char>,
    glyphs: BTreeMap<u32, (f64, &'static str)>,
    used: std::collections::BTreeSet<u32>,
}

fn xml(s: &str) -> String {
    s.chars().filter(|c| matches!(*c, '\t' | '\n' | '\r' | '\u{20}'..='\u{d7ff}' | '\u{e000}'..='\u{fffd}' | '\u{10000}'..='\u{10ffff}')).collect::<String>().replace('&', "&amp;").replace('<', "&lt;").replace('>', "&gt;")
        .replace('"', "&quot;").replace('\'', "&apos;")
}

fn cancelled(old:i32,new:i32)->usize {
    let retained=if old.signum()==new.signum(){new.abs()}else{0};
    (old.abs()-retained).max(0) as usize
}

impl Canvas {
    fn stem_offset(&self) -> f64 {
        if self.classica { self.glyphs[&0xe0a4].0/2. - self.pen.stem/2. } else { 0.53 }
    }

    fn new(font: &'static text::Font, classica: bool, henle: bool, center_marks: bool, edition:Option<Edition>) -> Self {
        let glyphs = include_str!("../../assets/smufl.tsv").lines().map(|line| {
            let mut fields = line.split('\t');
            let code = u32::from_str_radix(fields.next().unwrap(), 16).unwrap();
            let width = fields.next().unwrap().parse::<f64>().unwrap() / 250.;
            (code, (width, fields.next().unwrap()))
        }).collect();
        let bounds=include_str!("../../assets/ink.tsv").lines().map(|line|{
            let mut fields=line.split_whitespace();
            let id=u32::from_str_radix(fields.next().unwrap(),16).unwrap();
            (id,std::array::from_fn(|_| fields.next().unwrap().parse().unwrap()))
        }).collect();
        Self { edition,pen:Edition::pen(edition,classica),studio:false, henle, hn_curves:henle, center_marks, classica, font, bounds, profile:Default::default(), letters:BTreeMap::new(),missing:None,body: String::new(), glyphs, used: Default::default() }
    }

    fn glyph(&mut self, code: u32, x: f64, y: f64) -> f64 {
        let [l,t,r,b]=self.bounds[&code];
        self.profile.add(x+l,y+t,x+r,y+b);
        self.used.insert(code);
        write!(self.body, r##"<use xlink:href="#g{code:X}" transform="translate({x:.3} {y:.3})"/>"##).unwrap();
        self.glyphs[&code].0
    }

    fn line(&mut self, x: f64, y: f64, x2: f64, y2: f64, w: f64) {
        self.profile.add(x.min(x2)-w/2.,y.min(y2)-w/2.,x.max(x2)+w/2.,y.max(y2)+w/2.);
        write!(self.body, r#"<path stroke="black" stroke-width="{w}" d="M{x:.3} {y:.3}L{x2:.3} {y2:.3}"/>"#).unwrap();
    }

    fn text(&mut self, x: f64, y: f64, size: f64, anchor: &str, text: &str) {
        self.typeset(x,y,size,anchor,text,false);
    }

    fn typeset(&mut self, x:f64, y:f64, size:f64, anchor:&str, text:&str, italic:bool) {
        let width=self.font.width(text,size,italic);
        if width<=0. {return;}
        let style=if italic {"italic"}else{"normal"};
        let origin=x-match anchor {"end"=>width,"middle"=>width/2.,_=>0.};
        let scale=size/1000.;
        let face=italic as u8;
        write!(self.body,r#"<g aria-hidden="true" class="lettering" transform="translate({origin:.4} {y:.4}) scale({scale:.8})">"#).unwrap();
        self.font.run(text,italic,|ch,at| {
            let Some(path)=self.font.outline(ch,italic) else {
                self.missing.get_or_insert(ch);
                return;
            };
            self.letters.insert((italic,ch),path);
            if !path.is_empty() {
                write!(self.body,r##"<use x="{at:.2}" xlink:href="#t{face}_{:X}"/>"##,ch as u32).unwrap();
            }
        });
        // The text remains searchable and selectable even in viewers with
        // different font shaping. The visible layer never depends on CSS fonts.
        write!(self.body, r#"</g><text opacity="0" x="{x:.3}" y="{y:.3}" text-anchor="{anchor}" font-size="{size:.3}" font-style="{style}" textLength="{width:.3}" lengthAdjust="spacingAndGlyphs" xml:space="preserve">{}</text>"#, xml(text)).unwrap();
    }

    fn heading(&mut self, text:&str, x:f64, top:&mut f64, size:f64, limit:f64, anchor:&str) {
        for line in self.font.wrap(text,size,limit,false) {
            let fitted=size.min(limit/self.font.width(&line,1.,false));
            self.text(x,*top,fitted,anchor,&line);
            *top+=size*1.35;
        }
    }

    fn finish(&self, width: f64, height: f64, mm: f64) -> String {
        let mut svg = format!(r#"<svg xmlns="http://www.w3.org/2000/svg" xmlns:xlink="http://www.w3.org/1999/xlink" width="{:.3}mm" height="{:.3}mm" viewBox="0 0 {width:.3} {height:.3}" font-family="StafftypeText"><metadata>{}</metadata><defs>"#,
            width*mm, height*mm, xml(include_str!("../../assets/Bravura-OFL.txt")));
        if !self.letters.is_empty() {
            write!(svg,"<metadata>{}</metadata><style>",xml(include_str!("../../assets/fonts/NOTICE.txt"))).unwrap();
            for italic in [false,true] {
                if self.letters.keys().any(|&(i,_)|i==italic) {
                    let style=if italic {"italic"}else{"normal"};
                    write!(svg,"@font-face{{font-family:StafftypeText;font-style:{style};src:url(data:font/woff;base64,{}) format('woff')}}",self.font.woff(italic,self.letters.keys().filter_map(|&(i,c)|(i==italic).then_some(c as u16)).collect())).unwrap();
                }
            }
            svg.push_str("</style>");
            for ((italic,ch),path) in &self.letters {
                if path.is_empty() {continue;}
                write!(svg,r#"<path id="t{}_{:X}" d="{path}"/>"#,*italic as u8,*ch as u32).unwrap();
            }
        }
        for &code in &self.used {
            write!(svg, r#"<path id="g{code:X}" transform="scale(.004 -.004)" d="{}"/>"#, self.glyphs[&code].1).unwrap();
        }
        write!(svg, r#"</defs><rect width="100%" height="100%" fill="white"/>{}</svg>"#, self.body).unwrap();
        svg
    }

    fn small_clef(&mut self,clef:Clef,x:f64) {
        let (code,y)=match clef {
            Clef::Treble=>(0xe050,3.),Clef::Bass=>(0xe062,1.),
            Clef::Alto=>(0xe05c,2.),Clef::Tenor=>(0xe05c,1.),
        };
        let [l,t,r,b]=self.bounds[&code];
        self.profile.add(x+l*0.78,y+t*0.78,x+r*0.78,y+b*0.78);
        self.used.insert(code);
        write!(self.body,r##"<use class="clef-change" data-clef="{}" xlink:href="#g{code:X}" transform="translate({x:.3} {y}) scale(.78)"/>"##,clef.name()).unwrap();
    }

    fn header(&mut self, x: f64, top: f64, fifths: i32, keys: i32, meter: Option<Time>, clef:Clef) {
        let (glyph,line,_offset)=match clef {
            Clef::Treble=>(0xe050,3.,0.),Clef::Bass=>(0xe062,1.,1.),
            Clef::Alto=>(0xe05c,2.,0.5),Clef::Tenor=>(0xe05c,1.,-0.5),
        };
        self.glyph(glyph,x+0.6,top+line);
        self.signature(x+4.,top,fifths,keys,meter,clef,None);
    }

    fn signature(&mut self,mut x:f64,top:f64,fifths:i32,keys:i32,meter:Option<Time>,clef:Clef,cancel:Option<usize>) {
        let offset=match clef {Clef::Treble=>0.,Clef::Bass=>1.,Clef::Alto=>0.5,Clef::Tenor=>-0.5};
        let (code, positions) = if fifths >= 0 {
            (0xe262, [0.,1.5,-0.5,1.,2.5,0.5,2.])
        } else {
            (0xe260, [2.,0.5,2.5,1.,3.,1.5,3.5])
        };
        for y in positions.iter().take(fifths.unsigned_abs() as usize).skip(cancel.unwrap_or(0)) {
            let y=y+offset;
            let y=if clef==Clef::Tenor && fifths>0 && y<0. {y+3.5}else{y};
            self.glyph(if cancel.is_some() {0xe261}else{code}, x, top+y);
            x += 1.15;
        }
        x += (keys-fifths.abs()) as f64*1.15;
        if let Some(Time(n,d)) = meter {
            let pad = n.to_string().len().max(d.to_string().len());
            for (num,y) in [(n,top+1.),(d,top+3.)] {
                let digits = num.to_string();
                let mut dx = x+0.5+(pad-digits.len()) as f64*0.95;
                for digit in digits.bytes() {
                    let code = 0xe080+u32::from(digit-b'0');
                    self.glyph(code, dx+(1.9-self.glyphs[&code].0)/2., y);
                    dx += 1.9;
                }
            }
        }
    }

    fn bar(&mut self, mark: &str, x: f64, top: f64) {
        let bottom = top+4.;
        match mark {
            "|]" | ":|" => {
                self.line(x-0.8,top,x-0.8,bottom,self.pen.bar);
                self.line(x-0.25,top,x-0.25,bottom,0.5);
            }
            "|:" => {
                self.line(x+0.25,top,x+0.25,bottom,0.5);
                self.line(x+0.8,top,x+0.8,bottom,self.pen.bar);
            }
            "||" => {
                for dx in [-0.55,0.] { self.line(x+dx,top,x+dx,bottom,self.pen.bar); }
            }
            _ => self.line(x,top,x,bottom,self.pen.bar),
        }
        if matches!(mark,":|"|"|:") {
            let dx = if mark=="|:" {1.25} else {-1.65};
            for dy in [1.5,2.5] { self.glyph(0xe1e7,x+dx,top+dy); }
        }
    }
}

fn value(t: Time) -> f64 { t.0 as f64/t.1 as f64 }

/// Render written pitches in the active clef of each staff. Unsupported notation returns a diagnostic.
pub fn render(doc: &Document) -> Result<String,String> {
    Ok(engrave(doc,Format::Scroll)?.remove(0))
}

pub fn pages(doc:&Document)->Result<Vec<String>,String> {engrave(doc,Format::Pages)}

/// Standalone systems, suitable for flowing around text in a manual.
pub fn systems(doc:&Document)->Result<Vec<String>,String> {engrave(doc,Format::Systems)}

enum Format { Scroll, Pages, Systems }

fn engrave(doc:&Document,format:Format)->Result<Vec<String>,String> {
    let paginate=!matches!(format,Format::Scroll);
    let mut systems=Vec::new();
    let edition = Edition::ALL.into_iter().find(|e|e.family()==doc.style["music-font"]);
    let studio = edition.is_some();
    let henle = studio;
    let classica = match doc.style["music-font"].as_str() {
        _ if edition.is_some() => true,
        "Bravura" => false,
        name => return Err(format!("Font musicale sconosciuto: {name}")),
    };
    let length = |k:&str| doc.style[k].trim_end_matches("mm").parse::<f64>().unwrap();
    let mm = length("staff-size")/4.;
    let width=doc.paper_mm().0/mm;
    let margin = length("margin")/mm;
    let staffs:Vec<_>=doc.parts.iter().enumerate().filter(|(_,p)|p.voice.primary()).collect();
    let multi = staffs.len()>1;
    let font=text::font(&doc.style["text-font"]);
    let name_width=staffs.iter().map(|(_,p)|font.width(&p.id,1.6,false)).fold(8.4,f64::max);
    // Preorder groups close in reverse order. Siblings can share a lane,
    // while a parent must clear the widest chain of children.
    let mut inset=vec![0_f64;doc.groups.len()];
    let mut ancestors=Vec::new();
    let mut parents=Vec::new();
    for (i,g) in doc.groups.iter().enumerate() {
        ancestors.truncate(g.depth);
        parents.push(ancestors.last().copied());
        ancestors.push(i);
    }
    let mut label_gap=1.6_f64;
    for (i,g) in doc.groups.iter().enumerate().rev() {
        let span=inset[i]+if g.brace {2.05}else{1.15};
        if let Some(parent)=parents[i] {inset[parent]=inset[parent].max(span);}
        label_gap=label_gap.max(span+0.45);
    }
    let piano=edition.is_some() && staffs.len()==2 && staffs[0].1.id=="MD"
        && staffs[1].1.id=="MS" && doc.groups.iter().any(|g|g.brace);
    let gutter=if multi {name_width.min(width*0.22)+label_gap} else {0.};
    // Preserve the calibrated music width. Share the freed label lane
    // between both margins when hands are identified by their brace.
    let inset_piano=if piano {(gutter-label_gap)/2.}else{0.};
    let left=margin+gutter-inset_piano;
    let right = width-margin-inset_piano;
    let spacing = (4.+length("staff-spacing")/mm).max(9.);
    let system_gap = (4.+length("system-spacing")/mm).max(16.);
    if !width.is_finite() || !spacing.is_finite() || !system_gap.is_finite() || right-left<16. {
        return Err("Dimensioni di pagina o margini non validi".into());
    }
    let mut keys = 0;
    for p in &doc.parts {
        keys = keys.max(p.measures.iter().map(|m|m.fifths.abs()).max().unwrap_or(0));
        if keys>7 {return Err(format!("Armatura trasposta oltre sette alterazioni per {}",p.id))}
    }
    let mut c = Canvas::new(font,classica,henle,studio,edition);
    c.studio=studio;
    c.pen=c.pen.weight(doc.style.get("weight").map(String::as_str));
    let marks=include_str!("../../assets/marks.tsv");
    for line in marks.lines() {
        let mut f=line.split('\t');
        let code=u32::from_str_radix(f.next().unwrap(),16).unwrap();
        c.glyphs.insert(code,(f.next().unwrap().parse::<f64>().unwrap()/250.,f.next().unwrap()));
        c.bounds.insert(code,std::array::from_fn(|_| f.next().unwrap().parse().unwrap()));
    }
    c.hn_curves=doc.style.get("engraving").map_or(henle,|v|v=="Henle");
    // Distinct families in a large score, excluding piano braces.
    let orchestra=studio && c.hn_curves && staffs.len()>=10
        && doc.groups.iter().filter(|g|g.depth==0 && !g.brace).count()>=3;
    let mut top = margin+4.;
    if let Some(s) = doc.fields.get("title") {
        c.heading(s,width/2.,&mut top,if edition.is_some() {4.05}else{3.4},width-2.*margin,"middle");
    }
    if let Some(s) = doc.fields.get("composer") {
        c.heading(s,right,&mut top,if edition.is_some() {2.05}else{1.8},width-2.*margin,"end");
    }
    if doc.fields.contains_key("tempo") {
        c.glyph(0xe1d5,left,top);
        c.text(left+1.6,top,1.65,"start",&format!("= {}",doc.tempo));
        top+=4.;
    }
    top+=2.;
    let mut layouts=layout::prepare(doc,&c)?;
    let forced=editorial::cuts(doc,"break-after")?;
    let pages=editorial::cuts(doc,"page-after")?;
    if !forced.is_empty() && !pages.is_subset(&forced) {
        return Err("Ogni page-after deve coincidere con un break-after esplicito".into());
    }
    let runs=editorial::rests(doc,&layouts,&forced,&pages);
    layout::compress_rests(&mut layouts,&runs);
    // A changed signature belongs either to the system header or to the
    // measure, never to both. Use the same width when planning and painting.
    let initial=doc.parts[0].initial_repeat;
    let studio_hn=studio && c.hn_curves;
    let opening_change=studio_hn && staffs.iter().any(|(_,p)|p.measures[0].events[0].change.is_some());
    let headers:Vec<_>=layouts.iter().enumerate().map(|(i,l)| {
        let measures=&doc.parts[0].measures;
        let meter=(i==0 || measures[i].meter!=measures[i-1].meter).then_some(measures[i].meter);
        let keys=doc.parts.iter().map(|p|p.measures[i].fifths.abs()).max().unwrap_or(0);
        let time=meter.map_or(0.,|Time(n,d)|1.+1.9*n.to_string().len().max(d.to_string().len()) as f64);
        let header=left+5.+keys as f64*1.15+time;
        let pad=if i==0 && initial {2.}else if i>0 && layouts[i-1].crossing {if edition.is_some() {1.88}else{2.6}}else{0.};
        let cue=if i==0 && opening_change {3.05}else{0.};
        (meter,keys,header,header+pad+cue-l.prefix)
    }).collect();
    let plan=layout::breaks(&layouts,&forced,&pages,&runs,studio_hn,edition.is_some(),|i|right-headers[i].3)?;
    let mut notation_spans=vec![notation::Spans::default();doc.parts.len()];
    let mut connections:Vec<_>=doc.parts.iter().map(music::Spans::new).collect();
    let mut first=0;
    let mut floor=top-5.;
    while first<layouts.len() {
        let mut system_top=margin;
        let (meter,keys,header,start)=headers[first];
        let repeat=first==0 && initial;
        let (end,stretch)=plan[first];
        let edge=start+layouts[first..end].iter().map(|l|l.width(stretch)).sum::<f64>();
        let staffs=editorial::visible(doc,&staffs,first,end,&layouts);
        let mut staves=Vec::new();
        let mut shared=cross::Shared::default();
        let mut last=top;
        let mut previous:Option<skyline::Skyline>=None;
        for &(i,_) in &staffs {
            let outer=std::mem::take(&mut c.body);
            c.profile=layout::Profile::default();
            let count=doc.staff_end(i)-i;
            let mut pending=Vec::new();
            let mut ornaments=Vec::new();
            let mut signs=Vec::new();
            for v in i..i+count {
                let part=&doc.parts[v];
                let mut x=start;
                let spans=&mut connections[v];
                write!(c.body,r#"<g class="voice" data-part="{}">"#,xml(&part.id)).unwrap();
                spans.resume(header-0.35);
                let mut marks=Vec::new();
                for index in first..end {
                    let m=&part.measures[index];
                    let layout=&layouts[index];
                    if runs[index]==0 {continue;}
                    if runs[index]>1 {
                        let after=index+runs[index];
                        let to=x+layout.width(stretch);
                        if v==i {
                            write!(c.body,r#"<g class="measure" data-number="{}" data-last="{after}">"#,index+1).unwrap();
                            editorial::draw_rest(&mut c,x+layout.prefix,to,runs[index]);
                            c.bar(&part.measures[after-1].bar,to,0.);
                            c.body.push_str("</g>");
                        }
                        x=to;
                        continue;
                    }
                    let xs:Vec<_>=if editorial::whole_rest(m) {
                        let after_repeat=index>first && part.measures[index-1].bar=="|:";
                        let start=layout.prefix+if after_repeat {2.35}else{0.};
                        vec![x+(start+layout.width(stretch))*0.5]
                    } else {m.events.iter().map(|e|x+layout.x(e,stretch)).collect()};
                    for (e,&at) in m.events.iter().zip(&xs) {
                        shared.register(&c,staves.len(),e,at)?;
                        if e.verses>1 || !e.directives.is_empty() || layout.gliss_stop.contains_key(&e.pos.byte) {
                            signs.push((v,e,at,layout));
                        }
                        if let Some(code)=e.ornament {ornaments.push((code,at));}
                        if !e.directives.is_empty() {marks.push((e.directives.as_slice(),at));}
                        for (fraction,d) in &e.timed {
                            let stop=value(m.events[0].start)+value(m.meter);
                            let px=x+layout.timed_x(e,*fraction,stretch,stop);
                            marks.push((std::slice::from_ref(d),px));
                        }
                    }
                    write!(c.body,r#"<g class="measure" data-number="{}">"#,index+1).unwrap();
                    if v==i {
                        if layout.prefix>0. && index!=first {
                            let prev=&part.measures[index-1];
                            let remove=cancelled(prev.fifths,m.fifths);
                            let fifths=if prev.fifths==m.fifths {0}else{m.fifths};
                            let meter=(prev.meter!=m.meter).then_some(m.meter);
                            let mut at=x+if prev.bar=="|:" {2.35}else{0.52};
                            let clef=m.events[0].clef;
                            if remove>0 {
                                let old=prev.fifths.unsigned_abs() as usize;
                                c.signature(at,0.,prev.fifths,prev.fifths.abs(),None,clef,Some(old-remove));
                                at+=remove as f64*1.15+0.25;
                            }
                            c.signature(at,0.,fifths,fifths.abs(),meter,clef,None);
                        }
                        for (j,e) in m.events.iter().enumerate() {
                            if j==0 && index==0 && opening_change && let Some(clef)=e.change {
                                c.small_clef(clef,x-2.95);
                            }
                            if j!=0 && let Some(clef)=e.change {
                                c.small_clef(clef,x+layout.clef_x(e,stretch));
                            }
                        }
                    }
                    c.measure(&m.events,&xs,0.,m.fifths,spans,layout)?;
                    x+=layout.width(stretch);
                    if v==i {
                        // An impending change belongs before the bar, even at a break.
                        if let Some(next)=part.measures.get(index+1)
                            && let Some(clef)=next.events[0].change {
                            c.small_clef(clef,x-2.85-if m.bar=="|" {0.}else{0.85});
                        }
                        c.bar(&m.bar,x,0.);
                    }
                    c.body.push_str("</g>");
                }
                spans.split(&mut c,0.,edge-0.2);
                c.body.push_str("</g>");
                pending.push((v,marks));
            }
            // Ornaments sit above the completed local slur and beam profiles.
            for (code,x) in ornaments {
                let [l,_,r,b]=c.bounds[&code];
                let at=x-(l+r)*0.5;
                let top=c.profile.range(at+l-0.15,at+r+0.15).0.min(0.)-0.52-b;
                c.glyph(code,at,top);
            }
            // All voices must contribute ink before dynamics are fitted.
            for (v,marks) in pending {
                let spans=&mut connections[v];
                // Only material under a marking or wedge affects its baseline.
                let mut dynamic=0_f64;
                let mut wedge=spans.hairpin_start();
                for &(event,at) in &marks {
                    let mut opening=false;
                    for d in event {
                        if layout::label(d).is_some() || notation::special(&d.name) {continue;}
                        if matches!(d.name.as_str(),"dim"|"cresc") {
                            opening=true;
                            continue;
                        }
                        if let Some(x)=wedge.take() {
                            dynamic=dynamic.max(c.profile.range(x,at).1+1.70);
                        }
                        if d.name!="end" {
                            for (code,offset) in c.dynamic_run(&d.name) {
                                let x=at+offset;
                                let [left,top,right,_]=c.bounds[&code];
                                dynamic=dynamic.max(c.profile.range(x+left,x+right).1-top+0.57);
                            }
                        }
                    }
                    if opening {wedge=Some(at);}
                }
                if let Some(x)=wedge {dynamic=dynamic.max(c.profile.range(x,edge).1+1.70);}
                for (event,at) in marks {
                    c.markings(event,at,dynamic,spans);
                }
                spans.finish_wedge(&mut c,edge-0.2,dynamic);
            }
            notation::draw(&mut c,&signs,&mut notation_spans,i..i+count,header,edge,|v| {
                doc.parts[v].measures.get(end)?.events.first().map(|e|music::bounds(e).0)
            });
            let (high,low)=c.profile.range(header-1.,edge+1.);
            let outline=std::mem::take(&mut c.profile).skyline(header,edge);
            let y=match &previous {
                None=>top.max(floor-high+1.5),
                Some(above)=>{
                    let boundary=doc.groups.iter().filter(|g|g.start==i || g.end==i)
                        .map(|g|g.depth).min();
                    let extra=match boundary {Some(0)=>1.35,Some(_)=>0.62,None=>0.};
                    let inside=doc.groups.iter().any(|g|g.start<i && i<g.end);
                    let pad=if inside {0.86}else{1.25};
                    // HN 1822: median clear gap of eight piano systems.
                    let paired=doc.groups.iter().any(|g|g.brace && g.start<i
                        && doc.staff_end(g.start)==i && doc.staff_end(i)==g.end);
                    let spacing=if studio && c.hn_curves && paired {spacing.max(9.69)}else{spacing};
                    // Coriolan, p. 1. Conservative floors in staff spaces.
                    let floor=if orchestra && boundary==Some(0) {15.}
                        else if orchestra && inside && !paired {11.} else {0.};
                    // Keep the family's basic gap, increasing it in proportion
                    // to the occupied channel, up to the observed spread.
                    let relief=if floor>0. {
                        let cap=if boundary==Some(0) {1.25}else{3.};
                        (above.pressure(&outline)*0.72).min(cap)
                    }else{0.};
                    last+(spacing+extra).max(shared.gap(staves.len())).max(floor+relief).max(above.separation(&outline,pad+0.35*extra))
                },
            };
            previous=Some(outline);
            if staves.is_empty() {top=y;system_top=if first==0 {margin.min(y+high-0.4)}else{y+high.min(-3.8)-0.4};}
            last=y;
            floor=floor.max(y+low.max(5.5));
            staves.push((y,std::mem::replace(&mut c.body,outer)));
        }
        if first>0 {
            c.text(left,top-2.2,1.3,"middle",&(first+1).to_string());
        }
        if staffs.len()>1 {
            let bottom=last+4.;
            c.line(left,top,left,bottom,0.18);
            let mut bracket=|a:usize,b:usize,name:&str,depth:usize,brace:bool,offset:f64|{
                let top=staves[a].0;
                let bottom=staves[b].0+4.;
                write!(c.body,r#"<g class="staff-group" data-group="{}">"#,xml(name)).unwrap();
                let x=left-offset;
                if brace {
                    // A fixed stroke width in staff spaces, independent of the span.
                    let h=(bottom-top)/2.;
                    write!(c.body,r#"<g class="brace" transform="translate({:.3} {:.3}) scale(1 {h:.4})">"#,x-0.23,top+h).unwrap();
                    for dir in [-1,1] {
                        write!(c.body,r#"<path transform="scale(1 {dir})" d="M-1.48 0 C-.06 .18 -2.13 .71 0 1 C-1.42 .68 .62 .19 -1.03 0 Z"/>"#).unwrap();
                    }
                    c.body.push_str("</g>");
                } else {
                    c.line(x-0.55,top-0.15,x-0.55,bottom+0.15,0.42);
                    for (y,dir) in [(top,-1.),(bottom,1.)] {
                        c.line(x-0.67,y,x+0.3,y+dir*0.55,0.32);
                    }
                }
                if !name.is_empty() && depth==0 {
                    let mut x=start;
                    for k in first..end {
                        x+=layouts[k].width(stretch);
                        let mark=doc.parts[0].measures[k].bar.as_str();
                        let strokes:&[(f64,f64)]=match mark {
                            "|]"|":|"=>&[(-0.80,0.16),(-0.25,0.5)],"||"=>&[(-0.55,0.16),(0.,0.16)],
                            "|:"=>&[(0.25,0.5),(0.80,0.16)],_=>&[(0.,0.16)]
                        };
                        for &(dx,w) in strokes {c.line(x+dx,top,x+dx,bottom,if w==0.16 {c.pen.bar}else{w});}
                    }
                }
                c.body.push_str("</g>");
            };
            if doc.groups.is_empty() {bracket(0,staffs.len()-1,"",0,false,0.);}
            for (slot,g) in doc.groups.iter().enumerate() {
                let a=staffs.partition_point(|(v,_)|*v<g.start);
                let b=staffs.partition_point(|(v,_)|*v<g.end);
                if b>a+1 {bracket(a,b-1,&g.name,g.depth,g.brace,inset[slot]);}
            }
        }
        for (i,&(_,part)) in staffs.iter().enumerate() {
            let (y,body)=&staves[i];
            let y=*y;
            write!(c.body,r#"<g class="staff" data-part="{}">"#,xml(&part.id)).unwrap();
            if multi && !piano {
                let name = match part.id.as_str() {
                    "Violin_1" if first>0 && edition.is_some()=>"Vl. I",
                    "Violin_2" if first>0 && edition.is_some()=>"Vl. II",
                    "Viola" if first>0 && edition.is_some()=>"Vla.",
                    "Violoncello" if first>0 && edition.is_some()=>"Vc.",
                    "soprano"=>"Soprano", "alto"=>"Contralto", "tenor"=>"Tenore",
                    "baritone"=>"Baritono", id=>id,
                };
                let name=&name.replace('_'," ");
                let size=1.6_f64.min((gutter-label_gap)/font.width(name,1.,false));
                c.text(left-label_gap,y+2.+0.32*size,size,"end",name);
            }
            for k in 0..5 { c.line(left,y+k as f64,edge,y+k as f64,c.pen.staff); }
            c.header(left,y,part.measures[first].fifths,keys,meter,if first==0 && opening_change {part.clef}else{part.measures[first].events[0].clef});
            if repeat { c.bar("|:",start-2.,y); }
            write!(c.body,r#"<g transform="translate(0 {y:.3})">{body}</g></g>"#).unwrap();
        }
        shared.draw(&mut c,&staves);
        if paginate {
            systems.push(pages::System{staff:top,body:std::mem::take(&mut c.body),top:system_top,bottom:floor+0.5,
                turn:pages::turn_cost(doc,end,layouts[end-1].crossing),end});
        }
        top=last+system_gap;
        first=end;
    }
    if let Some(ch)=c.missing {
        return Err(format!("Glifo {ch:?} (U+{:04X}) non incluso nel font testuale",ch as u32));
    }
    if matches!(format,Format::Systems) {
        return Ok(systems.into_iter().map(|system|{
            c.body=format!(r#"<g transform="translate({:.4} {:.4})">{}</g>"#,1.-margin,1.-system.top,system.body);
            c.finish(width-2.*margin+2.,system.bottom-system.top+2.,mm)
        }).collect());
    }
    if paginate {
        let height=doc.paper_mm().1/mm;
        return pages::paginate(c,systems,width,height,margin,mm,(system_gap-10.).max(3.),!multi,doc,&pages);
    }
    Ok(vec![c.finish(width,floor+1.+margin,mm)])
}
