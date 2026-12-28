use super::*;
use std::collections::HashMap;

pub(super) fn label(d: &crate::Directive) -> Option<&str> {
    match d.name.as_str() {
        "text" | "slap" | "frullato" | "subtone" | "multiphonic" =>
            Some(d.argument.as_deref().unwrap_or(&d.name)),
        _ => None,
    }
}

#[derive(Default,Clone,Copy)]
struct Ink {
    left: f64,
    right: f64,
    ledger: bool,
}

impl Ink {
    fn clearance(self, next: Self) -> f64 {
        let mut width=self.right+next.left+0.30;
        if self.ledger && next.ledger { width=width.max(2.12); }
        if self.ledger && next.left>1.5 { width+=0.33; }
        width
    }
}

use super::elastic::Space;

pub(super) struct Layout {
    columns: Vec<(Time,Space)>,
    clefs: HashMap<usize,f64>,
    shifts: HashMap<usize,f64>,
    pub rest_limits: HashMap<usize,f64>,
    pub sign_offsets: HashMap<usize,f64>,
    pub gliss_stop: HashMap<usize,f64>,
    size: Space,
    pub crossing: bool,
    pub prefix:f64,
    repeat: bool,
    dense: bool,
    captions: Vec<(Space,f64)>,
}

impl Layout {
    pub fn width(&self, stretch: f64) -> f64 { self.size.at(stretch) }

    // Place a timed marking on the shared time grid. Interpolate only
    // between adjacent columns, even during a longer sustaining note.
    pub fn timed_x(&self,event:&Event,fraction:Time,stretch:f64,measure_end:f64)->f64 {
        let t=value(event.start)+value(event.duration)*value(fraction);
        let k=self.columns.partition_point(|(at,_)|value(*at)<t);
        if k==0 {return self.columns[0].1.at(stretch);}
        let (start,a)=self.columns[k-1];
        let (end,b)=self.columns.get(k).map(|(at,b)|(value(*at),b.at(stretch)))
            .unwrap_or((measure_end,self.width(stretch)));
        let ratio=((t-value(start))/(end-value(start))).clamp(0.,1.);
        a.at(stretch)+(b-a.at(stretch))*ratio
    }

    pub fn clef_x(&self,event:&Event,stretch:f64)->f64 {
        self.x(event,stretch)-self.clefs[&event.pos.byte]
    }

    pub fn x(&self, event:&Event, stretch: f64) -> f64 {
        let t=event.start;
        let i=self.columns.partition_point(|(s,_)|value(*s)<value(t));
        self.columns[i].1.at(stretch)+self.shifts.get(&event.pos.byte).copied().unwrap_or(0.)
    }
}

pub(super) fn prepare(doc: &Document, canvas:&Canvas) -> Result<Vec<Layout>, String> {
    let staves=doc.parts.iter().filter(|p|p.voice.primary()).count();
    // Clearance is measured from the first ink, not the centre of the note.
    // Allocate it before distributing the elastic part of each beat.
    // The vector examples share 1.50 spaces from the inner bar edge to
    // the first symbol origin. Wider signs keep their own ink envelope.
    let entrance=match (canvas.edition,staves) {
        _ if canvas.pen.arc.is_some()=>1.50+canvas.pen.bar/2.,
        (None,_)=>0.52,
        (Some(_),1)=>1.32,
        (Some(_),2)=>0.82,
        _=>1.15,
    };
    let solo=canvas.edition.is_some() && staves==1;
    let font=canvas.font;
    let second_width=2.*canvas.stem_offset();
    let extra_head=if canvas.classica {canvas.glyphs[&0xe0a4].0/2.-0.59}else{0.};
    let mut result = Vec::new();
    let mut states = vec![(false,false,false);doc.parts.len()];
    let mut carries=vec![notation::Carry::default();doc.parts.len()];
    for (index,m) in doc.parts[0].measures.iter().enumerate() {
        let mut times: Vec<_> = doc.parts.iter()
            .flat_map(|p| &p.measures[index].events).map(|e| e.start).collect();
        times.sort_by(|a,b| value(*a).total_cmp(&value(*b)));
        times.dedup();
        // For seconds and crossing voices, reserve the displaced head
        // before solving springs. Compatible unisons share the same centre.
        let mut shifts=HashMap::new();
        let mut rest_limits=HashMap::new();
        let mut sign_offsets=HashMap::new();
        let mut gliss_stop=HashMap::new();
        let mut clefs=HashMap::new();
        for (start,_) in doc.parts.iter().enumerate().filter(|(_,p)|p.voice==Voice::Upper) {
            let mut attacks:Vec<Vec<&Event>>=vec![Vec::new();times.len()];
            for part in &doc.parts[start..doc.staff_end(start)] {
                for e in &part.measures[index].events {
                    if e.spacer {continue;}
                    let k=times.partition_point(|t|value(*t)<value(e.start));
                    let (hi,lo)=music::bounds(e);
                    let mut dx=0_f64;
                    for &prev in &attacks[k] {
                        let (a,b)=music::bounds(prev);
                        if prev.written.is_empty() || e.written.is_empty() {
                            if prev.written.is_empty()!=e.written.is_empty() {
                                let (rest,high,low)=if e.written.is_empty() {(e,a,b)}else{(prev,hi,lo)};
                                let up=rest.voice.up();
                                let limit=if up {high-0.85}else{low+0.85};
                                let bound=rest_limits.entry(rest.pos.byte).or_insert(limit);
                                *bound=if up {bound.min(limit)}else{bound.max(limit)};
                            } else if prev.voice.up()==e.voice.up() {
                                dx=dx.max(shifts.get(&prev.pos.byte).copied().unwrap_or(0.)+1.65);
                            }
                            continue;
                        }
                        let same_side=e.voice.up()==prev.voice.up();
                        let unison=!same_side && prev.written==e.written && prev.nominal==e.nominal && e.written.len()==1;
                        let conflict=if e.nominal==Time(1,1) && prev.nominal==Time(1,1) {
                            (hi-b).max(a-lo)<1.
                        }else if same_side { (hi-b).max(a-lo)<4.0 }
                            else if e.voice.up() {a-lo<1.}else{hi-b<1.};
                        if unison || !conflict {continue;}
                        let second=|n:&Event|n.written.iter().enumerate().any(|(i,a)|
                            n.written[..i].iter().any(|b|(n.clef.row(*a)-n.clef.row(*b)).abs()==0.5));
                        let step=if prev.nominal==Time(1,1) || e.nominal==Time(1,1) {1.85}else{1.30+2.*extra_head};
                        let extra=usize::from(second(prev))+usize::from(second(e));
                        dx=dx.max(shifts.get(&prev.pos.byte).copied().unwrap_or(0.)+step+second_width*extra as f64);
                    }
                    if dx>0. {shifts.insert(e.pos.byte,dx);}
                    attacks[k].push(e);
                }
            }
        }
        // A beat in a different part may fall between two tuplet notes.
        // Divide the note's optical interval in proportion to elapsed time,
        // keeping all per-stream clearance rods active.
        let mut weights=vec![1_f64;times.len()];
        if doc.parts.len()>1 {
            for part in &doc.parts {
                for e in part.measures[index].events.iter().filter(|e|e.tuplet>0) {
                    let k=times.partition_point(|t|value(*t)<value(e.start));
                    let stop=value(e.start)+value(e.duration);
                    for j in k..times.len() {
                        if value(times[j])>=stop-1e-10 {break;}
                        let next=times.get(j+1).map_or(stop,|t|value(*t).min(stop));
                        let fraction=(next-value(times[j]))/value(e.duration);
                        weights[j]=weights[j].min(fraction.clamp(0.01,1.)*match e.tuplet {
                            7=>0.62,5=>0.83,_=>1.
                        });
                    }
                }
            }
        }
        let mut ink = vec![Ink::default();times.len()];
        let tail=match m.bar.as_str() {":|"=>1.98,"|]"|"||"=>0.98,_=>0.18};
        let mut rods=Vec::new();
        let mut timed_tail=0_f64;
        // Shared columns get one vote per staff with two adjacent stems.
        let mut optical_load=vec![0_f64;times.len()];
        let mut optics=vec![(0_f64,0_u32);times.len()];
        let mut adjacent=vec![0_f64;times.len()];
        let mut labels=Vec::new();
        let mut trailing=Vec::new();
        let mut upper_edges=HashMap::new();
        for ((part,(slur,tie,hairpin)),carry) in doc.parts.iter().zip(&mut states).zip(&mut carries) {
            if part.voice==Voice::Upper {upper_edges.clear();}
            let mut acc=HashMap::new();
            let events=&part.measures[index].events;
            let mut previous_stem:Option<(bool,(f64,f64))>=None;
            let mut last_text=None;
            let mut last_dynamic=None;
            let mut wedge_start=None;
            let mut prior:Option<(usize,Ink)>=None;
            let mut up=false;
            let mut group_end=0;
            for (event_idx,e) in events.iter().enumerate() {
                if e.spacer {group_end=event_idx+1;continue;}
                let fig=music::figure(e)?;
                let k=times.partition_point(|t|value(*t)<value(e.start));
                let col=&mut ink[k];
                let mut heads:Vec<_>=e.written.iter().map(|p| p.octave*7+p.step as i32).collect();
                heads.sort_unstable();
                let second=heads.windows(2).any(|w|w[1]-w[0]==1);
                // Seconds are displaced on only one side, determined by the
                // common stem direction of the complete beamed group.
                if event_idx==group_end {
                    group_end+=1;
                    while group_end<events.len() && events[group_end].beam_previous {group_end+=1;}
                    up=super::beams::stems_up(&events[event_idx..group_end]);
                }
                // Physical edges, in staff spaces. Reserve the actual side
                // occupied by displaced heads, dots, flags and ledger lines.
                let ledger=e.written.iter().any(|p|e.clef.row(*p)<=-1. || e.clef.row(*p)>=5.);
                let head:f64=if canvas.classica {
                    canvas.glyphs[&(0xe0a2+fig.power.min(2))].0/2.+0.01
                } else if fig.power==0 {0.86}else{0.60};
                let second_width=if canvas.henle && fig.power==1 {
                    canvas.glyphs[&0xe0a3].0-canvas.pen.stem
                } else {second_width};
                let mut left=head+if second && !up {second_width}else{0.};
                let mut right=head+if second && up {second_width}else{0.};
                let flagged=e.cross.is_none() && fig.power>2 && !e.beam_previous && !events.get(event_idx+1).is_some_and(|n|n.beam_previous);
                if e.written.is_empty() && !e.spacer {
                    let code=0xe4e3+fig.power;
                    let origin=canvas.glyphs[&code].0/2.;
                    let [l,_,r,_]=canvas.bounds[&code];
                    left=(origin-l+0.06).max(0.82);
                    right=(r-origin+0.06).max(0.82);
                }
                let shift:f64=if second && up {second_width}else{0.};
                if let Some(code)=e.ornament {
                    let [l,_,r,_]=canvas.bounds[&code];
                    let width=((r-l)*0.5+0.12).max(match code {0xe56c=>1.56,0xe566=>1.16,0xe567=>1.04,_=>0.});
                    left=left.max(width);right=right.max(width);
                }
                let mut dot_origin=shift+extra_head;
                if flagged && !e.written.is_empty() {
                    let flag_edge=if up {1.65+extra_head}else{0.78};
                    right=right.max(flag_edge);
                    if up {dot_origin=dot_origin.max(flag_edge-0.64);}
                }
                let dots=0.65*fig.dots.saturating_sub(1) as f64;
                if fig.dots>0 {right=right.max(dot_origin+1.4+dots);}
                let stack=accidentals::Stack::place(canvas,e,part.measures[index].fifths,*tie,&mut acc)?;
                if canvas.studio && canvas.hn_curves {
                    // A dense chord should retain a little air on its release.
                    // Simultaneous doubling does not multiply the correction.
                    let load=0.07*e.written.len().saturating_sub(1).min(3) as f64
                        +0.06*stack.signs.len().saturating_sub(1).min(3) as f64;
                    optical_load[k]=optical_load[k].max(load);
                }
                left+=stack.width+notation::reserve(e);
                if let Some((_,sign))=e.grace {
                    left+=music::grace_space(canvas,sign);
                }
                if stack.signs.len()>1 {left+=0.18;}
                if !stack.signs.is_empty() && e.written.iter().any(|p|e.clef.row(*p)<0. || e.clef.row(*p)>4.) {
                    left+=0.4;
                }
                // Keep the lower voice's signs left of both heads and
                // the entire opposing accidental column in close harmony.
                if e.voice!=Voice::Single && !e.written.is_empty() {
                    let (top,bottom)=music::bounds(e);
                    let (extent,last)=upper_edges.entry(k).or_insert((0_f64,bottom));
                    if !stack.signs.is_empty() && *extent>0. && top-*last<3.5 {
                        let extra=(*extent-head+0.18_f64).max(0.);
                        sign_offsets.insert(e.pos.byte,extra+shifts.get(&e.pos.byte).copied().unwrap_or(0.));
                        left+=extra;
                    }
                    *extent=extent.max(left);
                    *last=last.max(bottom);
                }
                if carry.gliss {gliss_stop.insert(e.pos.byte,left);}
                carry.track(e);
                notation::spacing(canvas,e,&mut left,&mut right);
                if e.slur_start {*slur=true;}
                if e.slur_end {*slur=false;}
                *tie=e.tie;
                let mut opening=false;
                let mut dynamic_pad=0_f64;
                for d in &e.directives {
                    if notation::special(&d.name) {continue;}
                    if let Some(text)=label(d) {
                        // Short playing instructions can share an onset interval
                        // on different levels. Keep prose on its own baseline.
                        let width=font.wrap(text,text::LABEL_SIZE,22.,true).iter()
                            .map(|s|font.width(s,text::LABEL_SIZE,true)).fold(0.,f64::max)+0.85;
                        trailing.push((k,width));
                        if d.name!="text" {continue;}
                        if let Some((prev,w))=last_text.take() {
                            if prev==k {
                                last_text=Some((k,width.max(w)));
                                continue;
                            }
                            labels.push((prev,k,w));
                        }
                        last_text=Some((k,width));
                    } else if matches!(d.name.as_str(),"dim"|"cresc") {
                        opening=true;
                    } else {
                        *hairpin=false;
                        if d.name!="end" {
                            let pad=if canvas.edition.is_some() {canvas.dynamic_pad(&d.name)+0.30}
                                else {d.name.len() as f64*0.85+0.35};
                            // Dynamics have their own baseline. Retain the
                            // bar margins and protect neighbouring dynamics.
                            dynamic_pad=pad;
                            if let Some((j,extent))=last_dynamic && j<k {
                                rods.push((j,k,extent+pad+0.55));
                            }
                            if k==0 {
                                // A low dynamic may share the bar's entrance
                                // clearance while keeping its own safety margin.
                                left=left.max(if solo {pad-entrance+0.30}else{pad});
                            }
                            else {rods.push((0,k,pad));}
                            if k+1==times.len() {right=right.max(pad);}
                            else {rods.push((k,times.len(),pad+tail));}
                            last_dynamic=Some((k,pad));
                        }
                    }
                }
                if !*hairpin && let Some((j,extent))=wedge_start.take() {
                    rods.push((j,k,extent+dynamic_pad+3.0));
                }
                if opening {
                    *hairpin=true;
                    wedge_start=Some((k,dynamic_pad));
                }
                // Timed wedges can begin halfway through a sustained
                // note. Keep the final fraction long enough for both arms.
                let mut timed_start=if opening {Some(0.)}else{None};
                for (fraction,d) in &e.timed {
                    let at=value(*fraction);
                    if solo && d.name=="end" && let Some(start)=timed_start.take()
                        && at>start && k+1==times.len() {
                        timed_tail=timed_tail.max(4.1/(at-start)).min(14.);
                    }
                    if matches!(d.name.as_str(),"dim"|"cresc") {timed_start=Some(at);}
                    *hairpin=d.name!="end";
                    wedge_start=None;
                }
                // Give an off-beat entrance on a held note a visible lead-in
                // even when the crescendo continues in the following bar.
                if solo && k+1==times.len() && let Some(start)=timed_start
                    && start>0. && start<1. {
                    timed_tail=timed_tail.max(5.5/(1.-start)).min(14.);
                }
                if e.tie {
                    let start=if fig.dots>0 {dot_origin+1.77+dots}else{shift+head+0.15};
                    right=right.max(start+1.15);
                }
                // Each instrument constrains its own consecutive attacks.
                // A sustaining voice can skip several shared time columns.
                let shift=shifts.get(&e.pos.byte).copied().unwrap_or(0.);
                right+=shift;
                let current=Ink{left,right,ledger};
                let stem=if fig.power==0 || e.written.is_empty() {None}
                    else {Some((up,music::bounds(e)))};
                if let (Some((before,_)),Some((a,(hi,lo))),Some((b,(top,bottom))))=(prior,previous_stem,stem)
                    && before+1==k {
                    let separation=(hi-bottom).max(top-lo).max(0.);
                    let adjustment=if a==b {0.}else if a {0.14}else{-0.10};
                    optics[before].0+=adjustment/(1.+0.10*separation);
                    optics[before].1+=1;
                }
                previous_stem=stem;
                if let Some((before,prev))=prior {
                    let distance=prev.clearance(current);
                    if before+1==k { adjacent[before]=adjacent[before].max(distance); }
                    else { rods.push((before,k,distance)); }
                }
                prior=Some((k,current));
                col.ledger|=ledger;
                col.left=col.left.max(left);
                col.right=col.right.max(right);
            }
            if let Some((k,last))=prior && k+1<times.len() {
                let edge=(last.right+0.30).max(if last.ledger {1.16}else{0.});
                rods.push((k,times.len(),edge+tail));
            }
        }
        // A clef can occupy space above or below a different staff's
        // intervening notes. Constrain only consecutive attacks on its own staff.
        for (start,part) in doc.parts.iter().enumerate().filter(|(_,p)|p.voice.primary()) {
            for e in part.measures[index].events.iter().skip(1).filter(|e|e.change.is_some()) {
                let k=times.partition_point(|t|value(*t)<value(e.start));
                let mut before=0;
                for voice in &doc.parts[start..doc.staff_end(start)] {
                    let events=&voice.measures[index].events;
                    let j=events.partition_point(|n|value(n.start)<value(e.start));
                    if j>0 {
                        let time=events[j-1].start;
                        before=before.max(times.partition_point(|t|value(*t)<value(time)));
                    }
                }
                let space=ink[before].clearance(ink[k])+2.96;
                if before+1==k {adjacent[before]=adjacent[before].max(space);}
                else {rods.push((before,k,space));}
                clefs.insert(e.pos.byte,ink[k].left+2.88);
            }
        }
        if !shifts.is_empty() {
            for k in 1..times.len() {
                adjacent[k-1]=adjacent[k-1].max(ink[k-1].clearance(ink[k]));
            }
        }
        let repeat_before=index>0 && doc.parts[0].measures[index-1].bar=="|:";
        let prefix=if index==0 {0.}else{
            doc.parts.iter().map(|p|{
                let prev=&p.measures[index-1];
                let now=&p.measures[index];
                let keys=if prev.fifths==now.fifths {0.}else{
                    let remove=cancelled(prev.fifths,now.fifths);
                    1.+1.15*(now.fifths.abs() as usize+remove) as f64+if remove>0 {0.25}else{0.}
                };
                keys+if now.meter==prev.meter {0.}else{
                    1.+1.9*now.meter.0.to_string().len().max(now.meter.1.to_string().len()) as f64
                }
            }).fold(0.,f64::max)
        };
        // Ledger lines and downward stems should not fuse with the
        // preceding barline, even in tightly justified ensemble music.
        let first_ink=if canvas.edition.is_some() && ink[0].ledger {ink[0].left.max(0.92)}else{ink[0].left};
        let air=if repeat_before {2.55+entrance-0.52}else{entrance};
        let mut size=Space::rigid(prefix+first_ink+air);
        let mut columns=Vec::new();
        for (i,t) in times.iter().enumerate() {
            columns.push((*t,size));
            let next=times.get(i+1).copied().map(value).unwrap_or(value(m.events[0].start)+value(m.meter));
            // The note's rhythmic space and the clearance for its ink
            // overlap. Only the larger constraint is binding.
            let beats=((next-value(*t))*8.).max(0.);
            let rhythm=(1.50+0.31*beats.max(1.).log2())*weights[i].max(0.62);
            let hard=if i+1==times.len() {
                (tail+(ink[i].right+0.30).max(if ink[i].ledger {1.16}else{0.})).max(timed_tail)
            } else { adjacent[i] };
            let minimum=if weights[i]<0.6 && hard==0. {1.5*weights[i]}else{hard.max(if i+1==times.len() {rhythm-0.38}else{rhythm})};
            // The common barline already supplies white space on every staff.
            let shared_tail=doc.parts.len()>1 && i+1==times.len() && times.len()>1;
            // Short subdivisions share a beat. Reduce only the surplus white
            // space, preserving the hard constraints for each simultaneous staff.
            let exponent=if canvas.studio && canvas.hn_curves {1.0} else {0.40};
            let elasticity=if shared_tail {beats.min(1.).powf(exponent)}
                else if beats>1. {beats.sqrt()}else{beats.powf(exponent)};
            let (sum,count)=optics[i];
            let correction=sum/count.max(1) as f64+optical_load[i];
            // Avoid giving every subdivision the full expansion of an
            // undivided beat when two hands play the same tuplet.
            let elasticity=if canvas.studio && canvas.hn_curves && count>=2 && beats<0.5 {
                elasticity*0.84
            }else{elasticity};
            // Single parts lack the ensemble alignment constraints.
            // Give fast passages more travel and reserve room for sustained
            // values, without scaling their physical collision limits.
            let spring=if solo {
                2.04*beats.powf(if beats<1. {0.72}else{0.53})+correction
            } else {elasticity+correction};
            let mut gap=Space::interval(minimum,rhythm,spring.max(0.2)*weights[i]);
            if solo {gap.proportional();}
            if shared_tail { gap.limit_expansion(0.75); }
            size.add(gap);
        }
        // Text occupies a separate lane. Its width may span several notes.
        // Spread only the missing distance over the entire interval.
        rods.extend(labels);
        rods.sort_by_key(|&(start,end,_)|(end-start,start));
        for (start,end,width) in rods {
            let after=columns.get(end).map_or(size.fixed,|c|c.1.fixed);
            let extra=(width-(after-columns[start].1.fixed)).max(0.);
            if extra>0. {
                for (j,(_,s)) in columns.iter_mut().enumerate().skip(start+1) {
                    s.add(Space::rigid(extra*((j-start) as f64/(end-start) as f64).min(1.)));
                }
                size.add(Space::rigid(extra));
            }
        }
        if doc.parts.iter().any(|part|part.measures.get(index+1)
            .is_some_and(|next|next.events[0].change.is_some())) {
            size.add(Space::rigid(3.05));
        }
        let captions=trailing.into_iter().map(|(k,w)|(columns[k].1,w)).collect();
        let dense=doc.parts.iter().any(|part|part.measures[index].events.iter().any(|e|e.written.len()>=5));
        result.push(Layout{prefix,clefs,rest_limits,sign_offsets,gliss_stop,shifts,dense,columns,size,captions,crossing:states.iter().any(|s|*s!=(false,false,false)) || carries.iter().any(notation::Carry::active),repeat:m.bar=="|:"});
    }
    Ok(result)
}

pub(super) fn compress_rests(layouts:&mut [Layout],runs:&[usize]) {
    for (bar,&len) in layouts.iter_mut().zip(runs) {
        if len==0 {bar.size=Space::default();}
        if len>1 {
            let min=8.+(len as f64).log2();
            bar.size=Space::rigid(bar.prefix);
            bar.size.add(Space::interval(min,min,3.));
        }
    }
}

// Optimize all line breaks together. A span is a cost, never a prohibition.
pub(super) fn breaks(layouts:&[Layout], forced:&std::collections::BTreeSet<usize>,
    pages:&std::collections::BTreeSet<usize>,runs:&[usize], studio:bool, editorial:bool, width:impl Fn(usize)->f64)
    -> Result<Vec<(usize,f64)>,String> {
    let n=layouts.len();
    let mut cost=vec![f64::INFINITY;n+1];
    let mut plan=vec![(0,0.);n];
    // A neighbouring system's distortion depends on where we enter it.
    // Keep an alternative per feasible span until both neighbours are known.
    struct Line { end:usize, fit:f64, score:f64, next:usize }
    let balance_lines=editorial && forced.is_empty();
    let mut lines:Vec<Vec<Line>>=(0..=n).map(|_|Vec::new()).collect();
    cost[n]=0.;
    for i in (0..n).rev() {
        if runs[i]==0 {continue;}
        let available=width(i);
        let mut total=Space::default();
        let mut dense_bars=0;
        let mut caption_limit=f64::INFINITY;
        for j in i..n {
            if j>i && (forced.contains(&j)||pages.contains(&j)) {break;}
            for &(at,width) in &layouts[j].captions {
                let mut prefix=total;
                prefix.add(at);
                let Some(limit)=prefix.limit(available-width) else {caption_limit=-1.;break;};
                caption_limit=caption_limit.min(limit);
            }
            if caption_limit<0. {break;}
            total.add(layouts[j].size);
            let Some(limit)=total.limit(available) else {break;};
            dense_bars+=usize::from(layouts[j].dense);
            if runs.get(j+1)==Some(&0) || layouts[j].repeat || (!forced.is_empty() && j+1<n && !forced.contains(&(j+1))) {continue}
            let stretch=limit.min(caption_limit);
            // Allow sustained clusters more room on a short final system.
            let cap=2.1+2.4*dense_bars as f64/(j+1-i) as f64;
            // Single unforced examples can sit at a reading width. Preserve
            // more travel for dense chord clusters.
            let reading=if editorial {0.65+0.35*dense_bars as f64/(j+1-i) as f64}else{1.};
            let fit=if forced.is_empty() && j+1==n {stretch.min(if i==0 {reading}else{cap})} else {stretch};
            let demand=if j+1==n {stretch.min(1.0)}else{stretch};
            let penalty=if demand<1. {12.*(1.-demand).powi(2)+65.*(0.20-demand).max(0.).powi(2)} else {1.1*(demand-1.).powi(2)};
            let short=if j+1==n && i>0 {
                22.*(1.-total.at(2.)/available).max(0.).powi(2)
            } else {0.};
            if balance_lines {
                let end=j+1;
                let local=5.0+penalty+short+if layouts[j].crossing {2.25}else{0.}
                    +18.*(0.82-demand).max(0.).powi(2);
                let mut line=Line{end,fit,score:if end==n {local}else{f64::INFINITY},next:0};
                for (idx,after) in lines[end].iter().enumerate() {
                    let delta=fit.ln_1p()-after.fit.ln_1p();
                    let widow=if end+1==n {4.}else{0.};
                    let candidate=local+after.score+10.*delta*delta+widow;
                    if candidate<line.score {line.score=candidate;line.next=idx;}
                }
                if line.score.is_finite() { lines[i].push(line); }
                continue;
            }
            // Compare the justified neighbours as well as each line's badness.
            // A ragged single line has no adjacent system to balance.
            let balance=if studio && forced.is_empty() && j+1<n {
                let neighbour:f64=plan[j+1].1;
                let diff=(1.+fit).ln()-(1.+neighbour).ln();
                8.*diff*diff+if j+2==n {3.}else{0.}
            }else{0.};
            let score=cost[j+1]+balance+7.+penalty+short+if layouts[j].crossing {1.6}else{0.};
            if score<cost[i] {
                cost[i]=score;
                plan[i]=(j+1,fit);
            }
        }
    }
    if balance_lines {
        if let Some((mut idx,start))=lines[0].iter().enumerate().min_by(|a,b|a.1.score.total_cmp(&b.1.score)) {
            cost[0]=start.score;
            let mut i=0;
            while i<n {
                let line=&lines[i][idx];
                plan[i]=(line.end,line.fit);
                i=line.end;
                idx=line.next;
            }
        }
    }
    if !cost[0].is_finite() {
        if !forced.is_empty() {return Err("Sistemi imposti troppo larghi o interrotti su un ritornello".into());}
        let bad=layouts.iter().enumerate().find(|(i,l)|l.size.fixed>width(*i));
        return Err(format!("Spazio insufficiente per la battuta {}. Riduci il pentagramma o i margini.",
            bad.map_or(1,|(i,_)|i+1)));
    }
    Ok(plan)
}

// A system is engraved once in staff coordinates. Retain the ink profile
// until text, dynamics and the next staff have been placed.
#[derive(Default)]
pub(super) struct Profile {
    boxes: Vec<[f64;4]>,
    captions: Vec<[f64;4]>,
}

impl Profile {
    pub fn add(&mut self, x:f64,y:f64,end:f64,bottom:f64) {
        self.boxes.push([x.min(end),y.min(bottom),x.max(end),y.max(bottom)]);
    }

    // Place each label on the nearest free level. Earlier labels need
    // not push the next one up if there is a gap below them.
    pub fn caption(&mut self, x:f64, end:f64, ceiling:f64)->f64 {
        let mut y=self.boxes.iter().filter(|b|b[0]<=end && b[2]>=x)
            .map(|b|b[1]).fold(0.,f64::min)-1.;
        y=y.min(ceiling);
        for b in self.captions.iter().rev() {
            if b[2]+0.45<x || b[0]>end+0.45 {continue;}
            if y+0.42>b[1]-0.249 && y-1.48<b[3]+0.249 {
                y=b[1]-0.67;
            }
        }
        let i=self.captions.partition_point(|b|b[1]<y-1.48);
        self.captions.insert(i,[x,y-1.48,end,y+0.42]);
        y
    }

    pub fn range(&self, x:f64,end:f64)->(f64,f64) {
        self.boxes.iter().chain(&self.captions).filter(|b|b[0]<=end && b[2]>=x)
            .fold((0.,4.),|(a,b),r|(a.min(r[1]),b.max(r[3])))
    }
}

impl Profile {
    pub fn skyline(mut self, left:f64, right:f64) -> skyline::Skyline {
        self.boxes.append(&mut self.captions);
        self.add(left,-0.06,right,4.06);
        // Keep clefs and key signatures clear even on a short final line.
        self.add(left-6.,-2.,left,6.);
        skyline::Skyline::from_boxes(self.boxes,0.22)
    }
}
