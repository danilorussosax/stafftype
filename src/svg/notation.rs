//! Traditional signs, including lines which continue across systems.
use super::*;
use std::ops::Range;

#[derive(Default,Clone)]
pub(super) struct Spans {
    pedal: bool,
    trill: bool,
    octave: Option<String>,
    gliss: Option<f64>,
    connector: [Option<char>;16],
}

// Independent lanes may overlap on one staff. Keep each carry across a
// bar until that lane is closed; empty measures cannot then be condensed.
#[derive(Clone,Copy,Default)]
pub(super) struct Carry {
    pedal:bool, octave:bool, trill:bool, lyric:u16, pub gliss:bool,
}
impl Carry {
    pub fn track(&mut self,e:&Event) {
        self.gliss=false;
        for d in &e.directives {
            match d.name.as_str() {
                "pedal"=>self.pedal=true,"release"=>self.pedal=false,
                "ottava"=>self.octave=true,"loco"=>self.octave=false,
                "trillstart"=>self.trill=true,"trillend"=>self.trill=false,
                "gliss"=>self.gliss=true,
                s if s.starts_with("lyric")=>{
                    let bit=1u16<<verse(s);
                    self.lyric &= !bit;
                    if d.argument.as_deref().is_some_and(|s|s.ends_with(['-','_'])) { self.lyric |= bit; }
                },
                _=>{}
            }
        }
    }
    pub fn active(&self)->bool { self.pedal||self.octave||self.trill||self.lyric!=0||self.gliss }
}

type Mark<'a> = (usize, &'a Event, f64, &'a layout::Layout);

fn verse(s:&str)->usize {
    s.strip_prefix("lyric").and_then(|v|v.parse::<usize>().ok()).unwrap_or(1).clamp(1,16)-1
}

pub(super) fn special(name:&str) -> bool {
    name.starts_with("lyric") || matches!(name, "finger"|"pedal"|"repedal"|"release"|"ottava"|"loco"|"arpeggio"|
        "gliss"|"trillstart"|"trillend"|"lyric"|"chord"|"tremolo")
}

fn tag<'a>(e:&'a Event,name:&str) -> Option<&'a str> {
    e.directives.iter().find(|d|d.name==name).map(|d|d.argument.as_deref().unwrap_or(""))
}

pub(super) fn strokes(e:&Event) -> usize {
    match tag(e,"tremolo") {Some("1")=>1,Some("3")=>3,_=>2}
}

pub(super) fn reserve(e:&Event) -> f64 {
    if tag(e,"arpeggio").is_some() {1.28} else {0.}
}

fn label_size(e:&Event)->f64 {
    if e.verses>1 {1.95}else{text::LABEL_SIZE}
}

pub(super) fn spacing(c:&Canvas,e:&Event,left:&mut f64,right:&mut f64) {
    for d in &e.directives {
        let w=match d.name.as_str() {
            s if s=="chord" || s.starts_with("lyric")=>c.font.width(d.argument.as_deref().unwrap_or(""),label_size(e),false)*0.5+0.35,
            "finger"=>d.argument.as_deref().unwrap_or("").split(',')
                .map(|s|c.font.width(s,1.55,false)).fold(0.,f64::max)*0.5+0.14,
            "gliss"=>{*right=right.max(3.35);continue;}
            "ottava"=>{*right=right.max(3.45);continue;}
            "trillstart"=>{*left=left.max(1.05);*right=right.max(2.85);continue;}
            "pedal"=>{*right=right.max(3.50);continue;}
            _=>continue,
        };
        *left=left.max(w);
        *right=right.max(w);
    }
}

// The number of waves adapts to the register, while the stroke stays
// constant. Draw a pair of opposed cubics per turn, with shared tangents.
fn wave(c:&mut Canvas, start:f64, end:f64, origin:f64, vertical:bool) {
    if end<=start {return;}
    let n=((end-start)/0.88).round().max(1.) as usize;
    let h=(end-start)/n as f64;
    let w=if vertical {0.25}else{0.20};
    let thickness=if vertical {0.185}else{0.155};
    let point=|s:f64,v:f64| if vertical {(origin+v,s)} else {(s,origin+v)};
    let (a,b)=point(start,0.);
    write!(c.body,r#"<path stroke="black" stroke-width="{thickness}" fill="none" stroke-linecap="round" d="M{a:.3} {b:.3}"#).unwrap();
    for i in 0..n*2 {
        let t=start+i as f64*h*0.5;
        let delta=if i%2==0 {w}else{-w};
        let (x1,y1)=point(t+h*0.16,delta);
        let (x2,y2)=point(t+h*0.34,delta);
        let (x3,y3)=point(t+h*0.5,0.);
        write!(c.body,"C{x1:.3} {y1:.3} {x2:.3} {y2:.3} {x3:.3} {y3:.3}").unwrap();
    }
    c.body.push_str("\"/>");
    let (x1,y1)=point(start,-w);
    let (x2,y2)=point(end,w);
    c.profile.add(x1-0.1,y1-0.1,x2+0.1,y2+0.1);
}

pub(super) fn arpeggio(c:&mut Canvas,x:f64,hi:f64,lo:f64) {
    c.body.push_str(r#"<g class="arpeggio">"#);
    wave(c,hi-0.54,lo+0.54,x-0.74,true);
    c.body.push_str("</g>");
}

fn word(c:&mut Canvas,x:f64,y:f64,size:f64,s:&str,italic:bool) {
    let half=c.font.width(s,size,italic)/2.;
    c.typeset(x,y,size,"middle",s,italic);
    c.profile.add(x-half,y-size*0.82,x+half,y+size*0.25);
}

fn finger(c:&mut Canvas,e:&Event,x:f64,s:&str) {
    let below=matches!(e.voice,Voice::Lower|Voice::Fourth);
    let digits:Vec<_>=s.split(',').collect();
    let w=digits.iter().map(|d|c.font.width(d,1.55,false)).fold(0.,f64::max)*0.5;
    let (top,bottom)=c.profile.range(x-w-0.1,x+w+0.1);
    let first=if below {bottom+1.65}else{top-0.55};
    c.body.push_str(r#"<g class="fingering">"#);
    for (i,d) in digits.iter().enumerate() {
        // Input order always follows pitch from low to high.
        let level=if below {digits.len()-1-i}else{i};
        let y=first+if below {1.33}else{-1.33}*level as f64;
        word(c,x,y,1.55,d,false);
    }
    c.body.push_str("</g>");
}

// Hold the extra line above the whole passage instead of bending it
// around individual ornaments. A system break has no terminal hook.
fn ottava(c:&mut Canvas, mut a:f64, b:f64, label:&str, start:bool, end:bool) {
    if b<=a {return;}
    let (high,low)=c.profile.range(a-0.75,b);
    let down=label.ends_with('b');
    let y=if down {low+1.76}else{high-1.6};
    write!(c.body,r#"<g class="ottava" data-shift="{label}">"#).unwrap();
    if start {
        let w=c.font.width(label,1.82,true);
        word(c,a-0.72+w/2.,y+0.54,1.82,label,true);
        a+=w-0.47;
    }
    if b>a {
        write!(c.body,r#"<path stroke="black" stroke-width="0.115" stroke-dasharray="0.48 0.32" d="M{a:.3} {y:.3}H{b:.3}"/>"#).unwrap();
        c.profile.add(a,y-0.06,b,y+0.06);
    }
    if end {c.line(b,y,b,y+if down {-0.9}else{0.9},0.12);}
    c.body.push_str("</g>");
}

fn trill(c:&mut Canvas,mut a:f64,b:f64,start:bool) {
    if b<=a {return;}
    let [l,_,r,bottom]=c.bounds[&0xe566];
    let y=c.profile.range(a-1.,b).0-0.55-bottom;
    c.body.push_str(r#"<g class="trill-line">"#);
    if start {
        c.glyph(0xe566,a-(l+r)*0.5,y);
        a+=(r-l)*0.5+0.18;
    }
    wave(c,a,b,y-0.51,false);
    c.body.push_str("</g>");
}

fn pedal(c:&mut Canvas,mut a:f64,b:f64,start:bool,end:bool,changes:&[f64]) {
    if b<=a {return;}
    let y=c.profile.range(a-0.72,b).1+1.87;
    c.body.push_str(r#"<g class="pedal">"#);
    if start {
        let w=c.font.width("Ped.",1.8,true);
        word(c,a-0.72+w/2.,y,1.8,"Ped.",true);
        a+=w-0.50;
    }
    for &at in changes {
        if at-0.42>a {c.line(a,y,at-0.42,y,0.12);}
        c.line(at-0.42,y,at,y-0.85,0.12);
        c.line(at,y-0.85,at+0.42,y,0.12);
        a=at+0.42;
    }
    if b>a {c.line(a,y,b,y,0.12);}
    if end {c.line(b,y,b,y-0.95,0.12);}
    c.body.push_str("</g>");
}

fn gliss(c:&mut Canvas,a:f64,y:f64,b:f64,z:f64) {
    if b<=a {return;}
    c.body.push_str(r#"<g class="glissando">"#);
    c.line(a,y,b,z,0.14);
    c.body.push_str("</g>");
}

fn connector(c:&mut Canvas,a:f64,b:f64,y:f64,kind:char) {
    let room=b-a;
    if room<0.24 {return;}
    if kind=='_' {
        c.line(a,y+0.15,b,y+0.15,0.095);
    } else {
        let count=(room/6.).ceil() as usize;
        let dash=(room*0.60).min(0.55);
        for i in 0..count {
            let at=a+(i as f64+0.5)*room/count as f64;
            c.line(at-dash/2.,y-0.36,at+dash/2.,y-0.36,0.10);
        }
    }
}

fn lane(c:&mut Canvas,list:&[Mark],state:&mut Spans,name:&str,header:f64,edge:f64,baseline:Option<f64>) {
    let lyric=name.starts_with("lyric");
    let mut previous=if lyric {state.connector[verse(name)].take().map(|ch|(header,ch))}else{None};
    if previous.is_none() && !list.iter().any(|&(_,e,_,_)|tag(e,name).is_some()) {return;}
    let (high,low)=c.profile.range(header,edge);
    let y=baseline.unwrap_or(if lyric {low+1.9}else{high-0.86});
    write!(c.body,r#"<g class="{name}">"#).unwrap();
    for &(_,e,x,_) in list {
        let Some(raw)=tag(e,name) else {continue};
        let suffix=raw.chars().last().filter(|ch|lyric && matches!(ch,'-'|'_'));
        let s=if suffix.is_some(){&raw[..raw.len()-1]}else{raw};
        let size=label_size(e);
        let half=c.font.width(s,size,false)*0.5;
        if let Some((a,ch))=previous {connector(c,a,x-half-0.18,y,ch);}
        word(c,x,y,size,s,false);
        previous=suffix.map(|ch|(x+half+0.18,ch));
    }
    if let Some((a,ch))=previous {
        connector(c,a,edge-0.22,y,ch);
        state.connector[verse(name)]=Some(ch);
    }
    c.body.push_str("</g>");
}

pub(super) fn draw(c:&mut Canvas,signs:&[Mark],states:&mut [Spans],voices:Range<usize>,
                   header:f64,edge:f64,next_y:impl Fn(usize)->Option<f64>) {
    for v in voices {
        let state=&mut states[v];
        let first=signs.partition_point(|s|s.0<v);
        let end=signs.partition_point(|s|s.0<=v);
        let list=&signs[first..end];
        let mut pedal_at=state.pedal.then_some((header,false));
        let mut trill_at=state.trill.then_some((header,false));
        let mut octave_at=state.octave.take().map(|text|(header,false,text));
        let mut changes=Vec::new();
        let mut slide=state.gliss.take().map(|y|(header,y));
        for &(_,e,x,l) in list {
            if let Some((a,y))=slide.take() {
                let b=x-l.gliss_stop.get(&e.pos.byte).copied().unwrap_or(0.78)-0.25;
                let z=music::bounds(e).0;
                let cut=((z-y)*0.12).clamp(-0.45,0.45);
                gliss(c,a,y+cut,b,z-cut);
            }
            if tag(e,"gliss").is_some(){
                let dots=music::figure(e).map_or(0.,|f|f.dots as f64);
                slide=Some((x+1.1+0.73*dots,music::bounds(e).0));
            }
            if let Some(s)=tag(e,"finger") {finger(c,e,x,s);}
        }
        if let Some((a,y))=slide {
            // Project the slide halfway to its target at the system break.
            // A horizontal stub would disappear into a staff line.
            let z=next_y(v).unwrap_or(y);
            let midway=(y+z)*0.5;
            gliss(c,a,y+((z-y)*0.06).clamp(-0.45,0.45),edge-0.27,midway);
            state.gliss=Some(midway);
        }
        for &(_,e,x,_) in list {
            for d in &e.directives {
                match d.name.as_str() {
                    "trillstart"=>trill_at=Some((x,true)),
                    "trillend"=>if let Some((a,start))=trill_at.take(){trill(c,a,x-0.75,start);},
                    "pedal"=>pedal_at=Some((x,true)),
                    "repedal"=>changes.push(x),
                    "release"=>if let Some((a,start))=pedal_at.take(){
                        pedal(c,a,x,start,true,&changes);
                        changes.clear();
                    },
                    _=>{}
                }
            }
        }
        state.trill=trill_at.is_some();
        if let Some((a,start))=trill_at {trill(c,a,edge-0.18,start);}
        state.pedal=pedal_at.is_some();
        if let Some((a,start))=pedal_at {pedal(c,a,edge-0.18,start,false,&changes);}
        // Octave lines belong outside the trill and the fingerings.
        for &(_,e,x,_) in list {
            if let Some(s)=tag(e,"ottava") {octave_at=Some((x,true,s.to_owned()));}
            if tag(e,"loco").is_some() && let Some((a,start,s))=octave_at.take(){
                ottava(c,a,x-0.92,&s,start,true);
            }
        }
        if let Some((a,start,s))=octave_at {
            ottava(c,a,edge-0.18,&s,start,false);
            state.octave=Some(s);
        }
        let last=list.iter().map(|(_,e,_,_)|usize::from(e.verses.saturating_sub(1)))
            .max().unwrap_or(0).max(state.connector.iter().rposition(Option::is_some).unwrap_or(0));
        let first_y=(last>0).then(||c.profile.range(header,edge).1+2.25);
        lane(c,list,state,"lyric",header,edge,first_y);
        for n in 2..=last+1 {
            let y=first_y.map(|y|y+(n-1) as f64*2.35);
            lane(c,list,state,&format!("lyric{n}"),header,edge,y);
        }
        lane(c,list,state,"chord",header,edge,None);
    }
}
