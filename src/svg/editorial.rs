//! Decisions that apply to whole measures or systems. Never delete events.
use super::*;
use std::collections::BTreeSet;

pub(super) fn cuts(doc:&Document,key:&str)->Result<BTreeSet<usize>,String> {
    let mut out=BTreeSet::new();
    if let Some(list)=doc.style.get(key) {
        for token in list.split_whitespace() {
            let k=token.parse::<usize>().map_err(|_|format!("Numero battuta non valido in {key}"))?;
            if k<=out.last().copied().unwrap_or(0) || k>=doc.parts[0].measures.len() {
                return Err(format!("Indicare battute crescenti prima dell’ultima per {key}"));
            }
            out.insert(k);
        }
    }
    Ok(out)
}

fn silent(m:&crate::Measure)->bool {
    m.events.iter().all(|e|e.written.is_empty() && e.directives.is_empty() &&
        e.timed.is_empty() && e.ornament.is_none() && e.change.is_none() &&
        e.grace.is_none() && !e.staccato && !e.slur_start && !e.slur_end &&
        !e.tremolo && e.tuplet==0 && e.nested.is_empty())
}

pub(super) fn visible<'a>(doc:&'a Document,all:&[(usize,&'a crate::Part)],start:usize,end:usize,
                         layouts:&[layout::Layout])->Vec<(usize,&'a crate::Part)> {
    if start==0 || doc.style.get("hide-empty").map(String::as_str)!=Some("on")
        || layouts[start-1].crossing {return all.to_vec();}
    let mut keep:Vec<_>=all.iter().copied().filter(|(i,_)|{
        doc.parts[*i..doc.staff_end(*i)].iter().any(|p|
            !p.measures[start..end].iter().all(silent)
            || p.measures.get(end).is_some_and(|m|m.events[0].change.is_some()))
    }).collect();
    // A brace represents a single instrument. Keep its hands together.
    if keep.is_empty(){return all.to_vec();}
    for g in doc.groups.iter().filter(|g|g.brace) {
        if keep.iter().any(|(i,_)|*i>=g.start && *i<g.end) {
            keep.extend(all.iter().copied().filter(|(i,_)|*i>=g.start && *i<g.end));
        }
    }
    keep.sort_by_key(|x|x.0);
    keep.dedup_by_key(|x|x.0);
    keep
}

// 1 for an ordinary bar, N at the start of an H-rest, 0 inside it.
pub(super) fn rests(doc:&Document,layouts:&[layout::Layout],breaks:&BTreeSet<usize>,
                    pages:&BTreeSet<usize>)->Vec<usize> {
    let mut result=vec![1;layouts.len()];
    let enabled=doc.style.get("multi-rests").map_or(doc.fields.contains_key("part-label"),|v|v=="on");
    if !enabled || doc.staff_end(0)!=doc.parts.len() {return result;}
    let eligible=|i:usize|layouts[i].prefix==0. && !layouts[i].crossing && (i==0 || !layouts[i-1].crossing)
        && doc.parts.iter().all(|p|!p.measures.get(i+1).is_some_and(|m|m.events[0].change.is_some()) && silent(&p.measures[i]) && p.measures[i].events.iter().all(|e|!e.spacer));
    let ms=&doc.parts[0].measures;
    let mut i=0;
    while i<ms.len() {
        if !eligible(i) {i+=1;continue;}
        let mut j=i+1;
        while j<ms.len() && eligible(j) && !breaks.contains(&j) && !pages.contains(&j)
            && ms[j-1].bar=="|" && ms[j].meter==ms[i].meter && ms[j].minor==ms[i].minor
            && ms[j].fifths==ms[i].fifths && ms[j].events[0].clef==ms[i].events[0].clef {
            j+=1;
        }
        result[i]=j-i;
        result[i+1..j].fill(0);
        i=j;
    }
    result
}

pub(super) fn draw_rest(c:&mut Canvas,left:f64,right:f64,count:usize) {
    let x=(left+right)*0.5;
    let half=((right-left)*0.5-1.6).clamp(1.7,9.);
    write!(c.body,r#"<g class="multi-rest" data-count="{count}">"#).unwrap();
    c.line(x-half,2.,x+half,2.,0.86);
    for edge in [x-half,x+half] {c.line(edge,1.,edge,3.,0.15);}
    let digits=count.to_string();
    let w=digits.bytes().map(|b|c.glyphs[&(0xe080+(b-b'0') as u32)].0).sum::<f64>();
    let mut dx=x-w*0.5;
    for b in digits.bytes(){dx+=c.glyph(0xe080+(b-b'0') as u32,dx,-1.65);}
    c.body.push_str("</g>");
}

// A full-bar rest belongs to the measure, independently of other staves' onsets.
pub(super) fn whole_rest(m:&crate::Measure)->bool {
    let [e]=m.events.as_slice() else {return false;};
    !e.spacer && e.voice==crate::Voice::Single && silent(m)
        && e.duration.reduce()==m.meter.reduce()
}
