use super::beams::{beam_profile, stems_up};
use super::*;
use std::collections::HashMap;

pub(super) fn grace_space(c:&Canvas,sign:Option<u32>)->f64 {
    3.10+sign.map_or(0.,|code|c.glyphs[&code].0*0.65+0.18)
}

impl Canvas {
    fn small(&mut self,code:u32,x:f64,y:f64) {
        let [l,t,r,b]=self.bounds[&code].map(|v|v*0.65);
        self.profile.add(x+l,y+t,x+r,y+b);
        self.used.insert(code);
        write!(self.body,r##"<use xlink:href="#g{code:X}" transform="translate({x:.3} {y:.3}) scale(.65)"/>"##).unwrap();
    }
}

pub(super) fn dynamic_glyph(b:u8)->u32 {
    match b {b's'=>0xe524,b'z'=>0xe525,b'p'=>0xe520,b'm'=>0xe521,_=>0xe522}
}

impl Canvas {
    // Use identical optical origins for the skyline and the final drawing.
    pub(super) fn dynamic_run(&self,name:&str) -> Vec<(u32,f64)> {
        // Bravura supplies complete dynamic clusters with their own
        // spacing. Centre the ink, including the overhang of p and f.
        if self.edition.is_some() {
            let code=match name {
                "p"=>0xe520, "f"=>0xe522, "ppp"=>0xe52a, "pp"=>0xe52b,
                "mp"=>0xe52c, "mf"=>0xe52d, "ff"=>0xe52f, "fff"=>0xe530,
                "fz"=>0xe535, "sf"=>0xe536, _=>return Vec::new(),
            };
            let [l,_,r,_]=self.bounds[&code];
            return vec![(code,-(l+r)*0.5)];
        }
        let mut dx=-0.8*name.len() as f64+0.15;
        name.bytes().map(|b|{
            let code=dynamic_glyph(b);
            let origin=dx;
            dx+=self.glyphs[&code].0;
            (code,origin)
        }).collect()
    }

    pub(super) fn dynamic_pad(&self,name:&str)->f64 {
        if self.edition.is_none() {return name.len() as f64*0.8;}
        self.dynamic_run(name).iter().map(|(code,x)|self.bounds[code][2]+x).fold(0.,f64::max)
    }
}

#[derive(Default)]
pub(super) struct Spans {
    // All y coordinates are relative to the staff, including on continuation lines.
    pub lower:std::collections::HashSet<usize>,
    entry: Option<f64>,
    slur: Option<curve::Phrase>,
    tie_clef: Clef,
    ties: Vec<(f64,f64,f64,bool)>,
    hairpin: Option<(f64,bool,bool)>,
}

impl Spans {
    pub fn new(part:&crate::Part)->Self { Self{lower:lower_phrases(part),..Default::default()} }
    pub fn hairpin_start(&self)->Option<f64> {self.hairpin.map(|h|h.0)}
    pub fn resume(&mut self, start:f64) {
        self.entry=Some(start);
        if let Some(phrase)=&mut self.slur { phrase.entry=Some(start); phrase.limits.clear(); }
        for (x,_,_,_) in &mut self.ties { *x=start; }
        if let Some((x,_,continued))=&mut self.hairpin { *x=start; *continued=true; }
    }

    pub fn split(&self, c:&mut Canvas, top:f64, end:f64) {
        if let Some(phrase)=&self.slur {
            phrase.draw(c,top,Some(end));
        }
        let mut shared=None;
        for &(x,y,dir,_) in &self.ties {
            c.tie(x,top,y,y,end,dir,self.entry==Some(x),true,&self.ties,&mut shared);
        }
    }

    pub fn finish_wedge(&self,c:&mut Canvas,end:f64,base:f64) {
        if let Some((x,cresc,continued))=self.hairpin {
            c.wedge(x,end,base-0.5,cresc,continued,true);
        }
    }
}

#[derive(Clone,Copy)]
pub(super) struct Figure { pub power: u32, pub dots: u32 }

pub(super) fn figure(e: &Event) -> Result<Figure,String> {
    for power in 0..=7 {
        for dots in 0..=2 {
            if e.nominal==Time((2<<dots)-1,1<<(power+dots)) {
                return Ok(Figure {power,dots});
            }
        }
    }
    Err(format!("Riga {}, colonna {}: durata {} da suddividere in figure legate",
                e.pos.line,e.pos.column,e.nominal))
}

pub(super) fn bounds(e: &Event) -> (f64,f64) {
    if e.written.is_empty() {return (2.,2.)}
    e.written.iter().map(|p|e.clef.row(*p)).fold((f64::MAX,f64::MIN),
        |(a,b),y| (a.min(y),b.max(y)))
}

// Subtract one space per voice, then pool adjacent inversions.
// Rounding each block to a staff space preserves the minimum separation.
pub(super) fn dot_rows(e:&Event)->Vec<f64> {
    let mut rows:Vec<_>=e.written.iter().copied().map(|p|e.clef.row(p)).collect();
    if rows.is_empty() {return vec![rest_row(e)-0.5];}
    rows.sort_by(f64::total_cmp);
    let mut blocks:Vec<(f64,usize)>=Vec::new();
    for (i,y) in rows.iter().enumerate() {
        let mut sum=y.ceil()-0.5-i as f64;
        let mut count=1;
        while let Some(&(prev,n))=blocks.last() {
            if prev*count as f64<=sum*n as f64 {break;}
            blocks.pop();
            sum+=prev;
            count+=n;
        }
        blocks.push((sum,count));
    }
    let mut i=0;
    for (sum,count) in blocks {
        let space=(sum/count as f64).floor()+0.5;
        for _ in 0..count {
            rows[i]=space+i as f64;
            i+=1;
        }
    }
    rows
}

fn rest_row(e:&Event)->f64 {
    match e.voice {Voice::Third=>-2.,Voice::Fourth=>6.,Voice::Upper=>0.,Voice::Lower=>4.,Voice::Single=>2.}
}

impl Canvas {
    pub(super) fn tuplet_number(&mut self,center:f64,y:f64,n:u8) {
        let code=0xe880+u32::from(n);
        let scale=0.82;
        let [l,t,r,b]=self.bounds[&code];
        let x=center-scale*(l+r)/2.;
        self.used.insert(code);
        self.profile.add(x+l*scale,y+t*scale,x+r*scale,y+b*scale);
        write!(self.body,r##"<use xlink:href="#g{code:X}" transform="translate({x:.3} {y:.3}) scale({scale})"/>"##).unwrap();
    }

    // Vertical end faces meet the stems exactly, even on a steep beam.
    pub(super) fn beam_segment(&mut self, x:f64,y:f64,end:f64,last:f64) {
        if self.edition.is_none() {self.line(x,y,end,last,0.50);return;}
        let h=self.pen.beam/2.;
        // Register a conservative staircase along the slope. A single
        // bounding box blocks useful space near the shorter stem.
        let n=((last-y).abs()/0.15).ceil().clamp(1.,16.) as usize;
        let (mut a,mut b)=(x,y);
        for i in 1..=n {
            let f=i as f64/n as f64;
            let (u,v)=(x+f*(end-x),y+f*(last-y));
            self.profile.add(a,b.min(v)-h,u,b.max(v)+h);
            (a,b)=(u,v);
        }
        write!(self.body,r#"<path class="beam-strip" d="M{x:.3} {:.3}L{end:.3} {:.3}V{:.3}L{x:.3} {:.3}Z"/>"#,
            y-h,last-h,last+h,y+h).unwrap();
    }

    fn wedge(&mut self, x:f64, end:f64, y:f64, cresc:bool, incoming:bool, outgoing:bool) {
        let a=if incoming {0.32} else if cresc {0.} else {0.56};
        let b=if outgoing {if incoming && cresc {0.48} else if incoming {0.16} else {0.32}}
              else if cresc {0.56} else {0.};
        self.body.push_str(r#"<g class="hairpin">"#);
        for side in [-1.,1.] {
            self.line(x,y+side*a,end,y+side*b,self.pen.hairpin);
        }
        self.body.push_str("</g>");
    }

    pub(super) fn markings(&mut self,directives:&[crate::Directive],x:f64,base:f64,spans:&mut Spans) {
        let mut above=f64::INFINITY;
        let mut opening=None;
        let mut pad=0.;
        let mut right=x;
        for d in directives {
            if notation::special(&d.name) {continue;}
            match d.name.as_str() {
                "cresc" | "dim" => opening=Some(d.name=="cresc"),
                "text"|"slap"|"frullato"|"subtone"|"multiphonic" => {
                    let s=d.argument.as_deref().unwrap_or(&d.name);
                    for line in self.font.wrap(s,text::LABEL_SIZE,22.,true).iter().rev() {
                        let width=self.font.width(line,text::LABEL_SIZE,true);
                        above=self.profile.caption(x-0.85,x+width-0.25,above);
                        self.typeset(x-0.6,above,text::LABEL_SIZE,"start",line,true);
                        above-=2.15;
                    }
                }
                name => {
                    if name!="end" {
                        pad=self.dynamic_pad(name);
                        for (code,offset) in self.dynamic_run(name) {
                            let dx=x+offset;
                            right=right.max(dx+self.bounds[&code][2]);
                            self.glyph(code,dx,base);
                        }
                    }
                    if let Some((start,cresc,continued))=spans.hairpin.take() {
                        self.wedge(start,x-pad-0.95,base-0.5,cresc,continued,false);
                    }
                }
            }
        }
        if let Some(cresc)=opening { spans.hairpin=Some((right+0.50,cresc,false)); }
    }

    pub(super) fn measure(&mut self, events:&[Event], xs:&[f64], top:f64,
                          fifths:i32, spans:&mut Spans, layout:&layout::Layout) -> Result<(),String> {
        let figures=events.iter().map(figure).collect::<Result<Vec<_>,_>>()?;
        let mut acc=HashMap::new();
        let mut from=0;
        while from<events.len() {
            if events[from].spacer {from+=1;continue;}
            let mut to=from+1;
            while to<events.len() && events[to].beam_previous {to+=1;}
            let group=&events[from..to];
            let up=stems_up(group);
            let sign=if up {-1.} else {1.};
            let stem_offset=self.stem_offset();
            let extra_head=if self.classica {self.glyphs[&0xe0a4].0/2.-0.59}else{0.};
            let self_hn=self.henle;
            let pen=self.pen;
            let cap=pen.stem/2.;
            let half_offset=self.glyphs[&0xe0a3].0/2.-cap;
            let stem_x=|i:usize| {
                if self_hn && figures[i].power==1 { xs[i]-sign*half_offset }
                else { xs[i]-sign*stem_offset }
            };
            let beamed=to>from+1;
            let levels=figures[from..to].iter().map(|f| f.power.saturating_sub(2)).max().unwrap();
            let mid=(xs[from]+xs[to-1])/2.;
            let (outer,slope)=beam_profile(group,&xs[from..to],up,levels,pen,self.edition.is_some());
            let beam_y=|i:usize| top+outer+slope*(xs[i]-mid);
            for i in from..to {
                let e=&events[i];
                let x=xs[i];
                let fig=figures[i];
                let (hi,lo)=bounds(e);
                write!(self.body,r#"<g class="event" data-start="{}" data-byte="{}" data-x="{x:.3}"{}>"#,e.start,e.pos.byte,if e.tie {r#" data-tied="true""#}else{""}).unwrap();
                // Place the number at the local beam, independently of other
                // registers in this system. Unbeamed groups retain a bracket.
                let mut number_below=false;
                let count=e.tuplet as usize;
                let triplet=if e.triplet>0 {
                    let j=i+1-e.triplet as usize;
                    if from<=j && to>=j+count {
                        // Offset from the nearest edge of the sloping beam,
                        // accounting for the full width of the upright numeral.
                        number_below=!up;
                        let clearance=0.36+0.55*slope.abs();
                        (beam_y(j)+beam_y(j+count-1))/2.-top+
                            if up {-clearance}else{clearance+1.23}
                    } else {
                        events[j..j+count].iter().map(|n|{
                            let (a,b)=bounds(n);
                            let length=3.45+pen.pitch*figure(n).unwrap().power.saturating_sub(4) as f64;
                            if a+b>4. {(a-length).min(2.)-0.6}else{a-1.25}
                        }).fold(-0.45,f64::min)
                    }
                } else {0.};
                let mut obstacles=Vec::new();
                let mut heads=Vec::new();
                let mut dot_shift=0.;
                if e.written.is_empty() {
                    let code=0xe4e3+fig.power;
                    let mut row=if fig.power==0 {(rest_row(e)-1.).max(0.)}else{rest_row(e)};
                    if let Some(&limit)=layout.rest_limits.get(&e.pos.byte) {
                        let [_,a,_,b]=self.bounds[&code];
                        row=if up {row.min((limit-b).floor())}else{row.max((limit-a).ceil())};
                    }
                    if fig.power<=1 && !(0.0..=4.0).contains(&row) {
                        self.line(x-0.86,top+row,x+0.86,top+row,pen.ledger);
                    }
                    dot_shift=row+f64::from(fig.power==0)-rest_row(e);
                    self.glyph(code,x-self.glyphs[&code].0/2.,top+row);
                } else {
                    let head=0xe0a2+fig.power.min(2);
                    let half=self.glyphs[&head].0/2.;
                    let stem_offset=if self_hn && fig.power==1 {half_offset}else{stem_offset};
                    let mut notes=e.written.clone();
                    notes.sort_by_key(|p|p.octave*7+p.step as i32);
                    if !up {notes.reverse();}
                    let mut previous=None;
                    let seconds=notes.windows(2).any(|w|(e.clef.row(w[0])-e.clef.row(w[1])).abs()==0.5);
                    let stack=accidentals::Stack::place(self,e,fifths,!spans.ties.is_empty(),&mut acc)?;
                    let edge=x-half-layout.sign_offsets.get(&e.pos.byte).copied().unwrap_or(0.)-if seconds && !up {2.*stem_offset}else{0.}
                        -if hi<0. || lo>4. {0.4}else{0.};
                    if notation::reserve(e)>0. {
                        let space=e.grace.map_or(0.,|(_,sign)|grace_space(self,sign));
                        notation::arpeggio(self,edge-stack.width-space,top+hi,top+lo);
                    }
                    if let Some((p,accidental))=e.grace {
                        let row=e.clef.row(p);
                        let gx=edge-stack.width-2.02;
                        let gy=top+row;
                        self.body.push_str(r#"<g class="grace">"#);
                        let half=self.glyphs[&0xe0a4].0*0.325;
                        let sx=gx+half-0.045;
                        for r in (row.ceil() as i32..0).chain(5..=row.floor() as i32) {
                            self.line(gx-0.62,top+r as f64,gx+0.62,top+r as f64,0.12);
                        }
                        if let Some(code)=accidental {
                            self.small(code,gx-0.80-self.glyphs[&code].0*0.65,gy);
                        }
                        self.small(0xe0a4,gx-half,gy);
                        self.line(sx,gy,sx,gy-2.48,0.095);
                        self.small(0xe240,sx-0.045,gy-2.48);
                        self.line(gx-0.21,gy-1.10,gx+1.35,gy-2.06,0.11);
                        self.body.push_str("</g>");
                        // Short acciaccatura slur on the head side. Avoid
                        // crossing the main stem or a column of accidentals.
                        if up && stack.signs.is_empty() && !seconds && !e.staccato && (row-lo).abs()<=3. {
                            let a=gy+0.78;
                            let b=top+lo+0.84;
                            self.ribbon("grace-slur",gx-0.04,x-0.24,
                                [a,a+0.46,b+1.02,b],[0.38,0.12],-0.13,false,false);
                        }
                        let (a,b)=self.profile.range(gx-0.63,gx+1.42);
                        for px in [gx-0.63,gx+1.42] {obstacles.push((px,a-top-0.45,b-top+0.45));}
                    }
                    for sign in stack.signs {
                        let at=edge-sign.offset;
                        self.glyph(sign.code,at,top+sign.row);
                        let limit=sign.row-sign.above-0.58;
                        let under=sign.row+sign.below+0.58;
                        let [l,_,r,_]=self.bounds[&sign.code];
                        for px in [at+l,at+r] { obstacles.push((px,limit,under)); }
                    }
                    for p in notes {
                        let y=top+e.clef.row(p);
                        let shift=if previous==Some(y-sign*0.5) {
                            previous=None; -sign*(2.*stem_offset)
                        } else {previous=Some(y);0.};
                        heads.push((e.clef.row(p),x+shift));
                        self.glyph(head,x-half+shift,y);
                    }
                    // Extend ledger lines along the side occupied by displaced heads.
                    for row in (hi.ceil() as i32..0).chain(5..=lo.floor() as i32) {
                        let y=top+row as f64;
                        let mut left=x;
                        let mut right=x;
                        for &(pitch,cx) in &heads {
                            if (pitch-row as f64).abs()<=0.5 {
                                left=left.min(cx);
                                right=right.max(cx);
                            }
                        }
                        // Shorten only the inward projection next to a tie.
                        let before=if spans.ties.is_empty() {0.33}else{0.17};
                        let after=if e.tie {0.17}else{0.33};
                        self.line(left-half-before,y,right+half+after,y,pen.ledger);
                    }
                    if fig.power>0 && e.cross.is_none() {
                        let sx=stem_x(i);
                        let sy=beam_y(i);
                        self.line(sx,top+if up {lo-0.16}else{hi+0.16},sx,sy,pen.stem);
                        if e.tremolo {
                            let mid=sy-sign*1.35;
                            let n=notation::strokes(e);
                            for j in 0..n {
                                let d=(j as f64-(n-1) as f64/2.)*0.64;
                                self.line(sx-0.60,mid+d+0.20,sx+0.60,mid+d-0.20,0.37);
                            }
                        }
                        if !beamed && fig.power>2 {
                            let flag=0xe240+(fig.power-3)*2+u32::from(!up);
                            self.glyph(flag,sx-if self.center_marks {cap}else{0.06},sy);
                        }
                    }
                    if e.staccato {
                        let y=if up {lo+1.}else{hi-1.};
                        let offset=if y.fract()==0. && (0.0..=4.0).contains(&y) {-sign*0.5}else{0.};
                        let (dx,dy)=if self.center_marks {
                            let [l,t,r,b]=self.bounds[&0xe4a2];
                            ((l+r)/2.,(t+b)/2.)
                        }else{(0.17,0.)};
                        self.glyph(0xe4a2,x-dx,top+y+offset-dy);
                    }
                }
                heads.sort_by(|a,b|a.0.total_cmp(&b.0));
                // Keep the entire dot column beyond an isolated up-flag.
                let mut dot_origin=heads.iter().map(|h|h.1).fold(x,f64::max)+extra_head;
                if up && e.cross.is_none() && !beamed && fig.power>2 && !heads.is_empty() {
                    let flag=0xe240+(fig.power-3)*2;
                    dot_origin=dot_origin.max(stem_x(i)+self.glyphs[&flag].0-0.7);
                }
                if fig.dots>0 {
                    let right=dot_origin;
                    for dot_y in dot_rows(e) {
                        let dot_y=dot_y+dot_shift;
                        for n in 0..fig.dots {
                            let px=right+1.+n as f64*0.65;
                            self.glyph(0xe1e7,px,top+dot_y);
                            for edge in [px,px+0.4] {
                                obstacles.push((edge,dot_y-0.64,dot_y+0.64));
                            }
                        }
                    }
                }
                // Match chord ties by pitch order even if the source note order,
                // stem direction or displacement of adjacent seconds changes.
                let tied_in=!spans.ties.is_empty();
                let last_dot=dot_origin
                    +1.77+0.65*(fig.dots.saturating_sub(1) as f64);
                let ties=std::mem::take(&mut spans.ties);
                let mut shared=None;
                for (&(start,y,dir,dense),&(row,anchor)) in ties.iter().zip(&heads) {
                    let target=heads.iter().filter(|h|dense || (h.0-row).abs()<=0.5)
                        .map(|h|h.1).fold(anchor,f64::min);
                    let inset=if fig.power==0 {0.99}else if dense {0.75+extra_head}else{0.80+extra_head};
                    let end=target-if self.hn_curves && ties.len()==1 && (y-2.)*dir>=2. {0.34}else{inset};
                    let incoming=spans.entry==Some(start);
                    // A continuation is a short reminder beside the receiving head.
                    let start=if incoming && self.hn_curves && ties.len()==1 {start.max(end-1.90)}else{start};
                    let dest=if spans.tie_clef==e.clef {y}
                        else if dense {row+dir*0.25}
                        else {off_line(row+dir*if row.fract()==0. {0.25}else{0.19},dir)};
                    if let Some(profile)=self.tie(start,top,if incoming {dest}else{y},dest,end,dir,incoming,false,&ties,&mut shared) {
                        let handle=self.tie_arm(end-start)*(end-start);
                        for t in [0.,0.15,0.35,0.5,0.65,0.85,1.] {
                            let px=curve::cubic([start,start+handle,end-handle,end],t);
                            let py=curve::cubic(profile,t);
                            obstacles.push((px,py-0.58,py+0.58));
                        }
                    }
                }
                if e.tie {
                    let dense=heads.windows(2).any(|w|w[1].0-w[0].0<=0.5);
                    spans.tie_clef=e.clef;
                    spans.ties=heads.iter().map(|&(row,at)| {
                        let dir=if e.voice!=Voice::Single {sign} else if hi!=lo && row<(lo+hi)/2. {-1.} else if hi!=lo {1.} else {-sign};
                        let offset=if row.fract()==0. {0.25}else{0.19};
                        let right=heads.iter().filter(|h|dense || (h.0-row).abs()<=0.5)
                            .map(|h|h.1).fold(at,f64::max);
                        if self.hn_curves && heads.len()==1 && (row-2.)*dir>=1.5 && !e.staccato {
                            // A dotted note can start directly below the head once
                            // the tip is clear of the outer staff line and dot.
                            let lift=(2.55-(row-2.)*dir).max(0.94);
                            return (right+0.34,row+dir*lift,dir,false);
                        }
                        let start=if fig.dots>0 {last_dot}else{right+if fig.power==0 {0.99}else if dense {0.75+extra_head}else{0.80+extra_head}};
                        (start,if dense {row+dir*0.25}else{off_line(row+dir*offset,dir)},dir,dense)
                    }).collect();
                }
                if e.slur_start {
                    spans.slur=Some(curve::Phrase{below:match e.voice {Voice::Single=>spans.lower.contains(&e.pos.byte),Voice::Upper|Voice::Third=>false,Voice::Lower|Voice::Fourth=>true},..Default::default()});
                }
                if let Some(phrase)=&mut spans.slur {
                    // Work in a reflected coordinate system for downward curves.
                    let below=phrase.below;
                    let axis=if below {-1.}else{1.};
                    let row=if below {lo}else{hi};
                    let head=if below {heads.last()}else{heads.first()}.unwrap();
                    let stem_side=up!=below && fig.power!=0;
                    let anchored=e.slur_start || e.slur_end;
                    let mut at=head.1;
                    if anchored && !stem_side {
                        // Point just inside the head, keeping a staccato centred.
                        let inset=if e.staccato {0.}else{0.08};
                        at+=if e.slur_start {inset}else{-inset};
                    }
                    // Keep the tip outside the head, preferring the inside of
                    // a space when a note lies on a staff line.
                    let mut gap:f64=if anchored && !stem_side {
                        if row.fract()==0. && (0.0..=4.0).contains(&(row-axis)) {1.19}else{1.04}
                    } else if row.fract()==0. {0.78}else{0.88};
                    if !stem_side && e.staccato {
                        let mark=row-axis;
                        gap=if mark.fract()==0. && (0.0..=4.0).contains(&mark) {2.15}else{1.65};
                    }
                    if (e.tie || tied_in) && (!stem_side || hi!=lo) {gap=gap.max(1.7_f64);}
                    let mut limit=axis*row-gap;
                    if stem_side {
                        // An adjacent beamed run needs a clear approach
                        // above its stems, especially under a tuplet numeral.
                        let near_run=if e.slur_start && events.get(i+2).is_some_and(|n|n.beam_previous) {
                            let mut end=i+3;
                            while end<events.len() && events[end].beam_previous {end+=1;}
                            events[i+1].triplet>0 || stems_up(&events[i+1..end])==up
                        }else if e.slur_end && i>0 && events[i-1].beam_previous {
                            let mut start=i-1;
                            while start>0 && events[start].beam_previous {start-=1;}
                            events[i-1].triplet>0 || stems_up(&events[start..i])==up
                        }else{false};
                        if anchored && !beamed && fig.power<=2 && !near_run {
                            // Enter the phrase between the two stems.
                            at=stem_x(i)+if e.slur_start {0.46}else{-0.46};
                            limit=limit.min(axis*(beam_y(i)-top)+if e.staccato {0.85}else{2.35});
                        } else {
                            at=stem_x(i);
                            limit=limit.min(axis*(beam_y(i)-top)-if anchored {0.60}else{0.66});
                        }
                    }
                    if stem_side && !beamed && fig.power>2 {
                        let tip=beam_y(i)-top;
                        let flag=0xe240+(fig.power-3)*2+u32::from(!up);
                        if self.edition.is_some() {
                            // Multi-flag glyphs can protrude past the stem tip.
                            let [l,t,r,b]=self.bounds[&flag];
                            let origin=stem_x(i)-if self.center_marks {cap}else{0.06};
                            let above=tip+(t-0.4).min(-0.6);
                            let under=tip+(b+0.4).max(0.6);
                            limit=limit.min(if below {-under}else{above});
                            for px in [origin+l,origin+r] {
                                obstacles.push((px,above,under));
                            }
                        } else {
                            let right=stem_x(i)-0.06+self.glyphs[&flag].0;
                            obstacles.push((right,tip-0.6,tip+0.6));
                        }
                    }
                    if e.triplet>0 && below==number_below {
                        let j=i+1-e.triplet as usize;
                        let center=(xs[j]+xs[j+count-1])/2.+if from<=j && to>=j+count {-sign*stem_offset}else{0.};
                        let bracket=events[j+1..j+count].iter().any(|e|!e.beam_previous);
                        if bracket {limit=limit.min(triplet-1.28);}
                        if e.triplet==e.tuplet/2+1 {
                            for px in [center-0.56,center+0.56] {
                                obstacles.push((px,triplet-1.68,triplet+0.48));
                            }
                        }
                    }
                    // Keep the musical endpoints first and last. Dots on the
                    // opening chord and accidentals on the final chord lie inside.
                    let samples=obstacles.iter().filter(|&&(px,_,_)|
                        (!e.slur_start || px>at) && (!e.slur_end || px<at))
                        .map(|&(px,above,under)|(px,if below {-under}else{above}));
                    if !e.slur_start {phrase.limits.extend(samples.clone());}
                    if anchored {
                        limit=axis*off_line(axis*limit,-axis);
                    } else {
                        // Test both shoulders of the occupied region, not only its centre.
                        let radius=if self.studio && self.hn_curves {self.glyphs[&(0xe0a2+fig.power.min(2))].0*0.5+0.06}else{0.54};
                        phrase.limits.push((at-radius,limit));
                        phrase.limits.push((at+radius,limit));
                    }
                    phrase.limits.push((at,limit));
                    if e.slur_start {phrase.limits.extend(samples);}
                }
                if e.slur_end {
                    spans.slur.take().unwrap().draw(self,top,None);
                }
                if count>0 && e.triplet==e.tuplet {
                    let center=(xs[i+1-count]+x)/2.+if from<=i+1-count && to>i {-sign*stem_offset}else{0.};
                    let y=top+triplet;
                    self.tuplet_number(center,y,e.tuplet);
                    if from>i+1-count {
                        for (a,b) in [(xs[i+1-count],center-1.),(x,center+1.)] {
                            self.line(a,y-0.7,b,y-0.7,0.12);
                            self.line(a,y-0.7,a,y-0.1,0.12);
                        }
                    }
                }
                self.body.push_str("</g>");
            }
            if beamed {
                write!(self.body,r#"<g class="beam" data-from="{from}" data-to="{}">"#,to-1).unwrap();
                for level in 0..levels {
                    let has=|i:usize| figures[i].power>level+2;
                    let dy=-sign*((if self.edition.is_some() {pen.beam/2.}else{0.23})+pen.pitch*level as f64);
                    for i in from..to {
                        if !has(i) {continue}
                        let x=stem_x(i);
                        let y=beam_y(i)+dy;
                        if i+1<to && has(i+1) {
                            // Include stem overhangs on the same straight line.
                            self.beam_segment(x-cap,y-cap*slope,stem_x(i+1)+cap,beam_y(i+1)+dy+cap*slope);
                        } else if i==from || !has(i-1) {
                            if self.edition.is_some() {
                                // Prefer the side connected at the parent level.
                                // Break ties at the written subdivision, including tuplets.
                                let right=if i==from {true}else if i+1==to {false}else {
                                    let left=figures[i-1].power>level+1;
                                    let right=figures[i+1].power>level+1;
                                    let position=if events[i].triplet>0 {
                                        let start=i+1-events[i].triplet as usize;
                                        events[start..i].iter().map(|n|value(n.nominal)).sum()
                                    }else {value(events[i].start)-value(events[0].start)};
                                    let phase=position*(1u32<<(level+2)) as f64;
                                    if left!=right {right}else{(phase-phase.round()).abs()<1e-6}
                                };
                                let neighbor=if right {i+1}else{i-1};
                                let len=(0.5*(stem_x(neighbor)-x).abs()).min(1.25);
                                let (a,b)=if right {(-cap,len)}else{(-len,cap)};
                                self.beam_segment(x+a,y+slope*a,x+b,y+slope*b);
                            }else{
                                let dx=if i==from {1.25}else{-1.25};
                                self.beam_segment(x,y,x+dx,y+slope*dx);
                            }
                        }
                    }
                }
                self.body.push_str("</g>");
            }
            from=to;
        }
        self.nested_tuplets(events,xs,top);
        Ok(())
    }
}

// Look ahead to the last event even across system breaks. A beam shares a
// stem direction, including when a phrase starts in the middle of the beam.
pub(super) fn lower_phrases(part:&crate::Part)->std::collections::HashSet<usize> {
    let mut lower=std::collections::HashSet::new();
    let mut run=Vec::new();
    let mut all_up=false;
    for m in &part.measures {
        let mut i=0;
        while i<m.events.len() {
            let mut end=i+1;
            while end<m.events.len() && m.events[end].beam_previous {end+=1;}
            let group=&m.events[i..end];
            let up=stems_up(group);
            for e in group {
                if e.slur_start {all_up=true;}
                if all_up {
                    all_up=up && value(e.nominal)<1.;
                    run.push(e.pos.byte);
                }
                if e.slur_end {
                    if all_up {lower.extend(run.iter().copied());}
                    all_up=false;
                    run.clear();
                }
            }
            i=end;
        }
    }
    lower
}

pub(super) fn off_line(y:f64, direction:f64)->f64 {
    if (0.0..=4.0).contains(&y.round()) && (y-y.round()).abs()<0.2 {
        y.round()+direction*0.22
    } else {y}
}
