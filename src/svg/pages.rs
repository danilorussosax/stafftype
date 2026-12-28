//! Page breaking in staff spaces. Systems are indivisible and share one scale.
use super::*;

pub(super) struct System {
    pub body:String,
    pub top:f64,
    pub staff:f64,
    pub bottom:f64,
    pub turn:f64,
    pub end:usize,
}

pub(super) fn turn_cost(doc:&Document,end:usize,crossing:bool)->f64 {
    if crossing {return 8.;}
    // For a group use the least convenient player's rest.
    doc.parts.iter().map(|p|{
        // Combine the release before the fold and the time before re-entry.
        // Two seconds at the indicated quarter-note tempo is our target.
        let (before,after)=p.measures.split_at(end);
        let free=|e:&&Event|e.written.is_empty() && e.directives.is_empty() && e.timed.is_empty();
        let quarters=4.*before.iter().rev().flat_map(|m|m.events.iter().rev()).take_while(free)
            .chain(after.iter().flat_map(|m|&m.events).take_while(free))
            .map(|e|value(e.duration)).sum::<f64>();
        (1.-quarters*30./f64::from(doc.tempo)).max(0.)
    }).fold(0.,f64::max)
}

pub(super) fn paginate(mut c:Canvas, systems:Vec<System>, width:f64, height:f64,
                       margin:f64, mm:f64, gap:f64, solo:bool,
                       doc:&Document,forced:&std::collections::BTreeSet<usize>)->Result<Vec<String>,String> {
    let first_page=doc.style.get("first-page").and_then(|v|v.parse().ok()).unwrap_or(1usize);
    let running=doc.style.get("header").or_else(||doc.fields.get("part-label")).map(String::as_str).unwrap_or("");
    let headroom=if running.is_empty() {0.}else{4.};
    let room=height-2.*margin-4.;
    let footer=doc.style.get("footer");
    let available=|i:usize|if i==0 {room}else{room-headroom};
    if room<=headroom || !room.is_finite() {return Err("Margini verticali non validi".into());}
    let scale=systems.iter().enumerate().map(|(i,s)|available(i)/(s.bottom-s.top)).fold(1.,f64::min);
    // Requested distance between top staff lines, independent of the ink gap.
    let part_pitch=doc.style.get("part-pitch")
        .and_then(|v|v.strip_suffix("mm")?.parse::<f64>().ok())
        .map(|v|v/(mm*scale));
    if part_pitch.is_some_and(|v| !v.is_finite() || v<=0.) {
        return Err("Distanza tra righi non valida".into());
    }
    let n=systems.len();
    let mut best=vec![[f64::INFINITY;2];n+1];
    let mut next=vec![[0;2];n];
    best[n]=[0.;2];
    // State includes facing-page parity. Prefer a rest before turning an odd page.
    for i in (0..n).rev() {
        let capacity=available(i)/scale;
        let mut occupied=0.;
        for j in i..n {
            if j>i && forced.contains(&systems[j-1].end) {break;}
            occupied+=systems[j].bottom-systems[j].top+if j>i {gap}else{0.};
            if occupied>capacity+1e-6 {break;}
            let slack=(capacity-occupied)/capacity;
            let cost=30.+slack*slack*if j+1==n {22.}else{60.}
                +if i==j && j+1==n && n>1 {4.}else{0.};
            for parity in 0..2 {
                let turn=if j+1==n {0.}else if parity==0 {systems[j].turn*0.25}
                    else if doc.fields.contains_key("part-label") {systems[j].turn*5.}
                    else {systems[j].turn*1.5};
                let score=cost+turn+best[j+1][1-parity];
                if score<best[i][parity] {best[i][parity]=score;next[i][parity]=j+1;}
            }
        }
    }
    let mut pages=Vec::new();
    let mut i=0;
    while i<n {
        let capacity=available(i)/scale;
        let page=pages.len()+first_page;
        let end=next[i][page%2];
        if end<=i {return Err("Impossibile collocare un sistema sulla pagina".into());}
        let block=&systems[i..end];
        let ink:f64=block.iter().map(|s|s.bottom-s.top).sum();
        // Spread a substantial final page as generously as its facing page.
        // Leave small fragments compact, including single-system excerpts.
        let fill=(ink+gap*(block.len()-1) as f64)/capacity;
        let extra=if c.edition.is_some() {
            4.+((fill-0.42)*32.).clamp(0.,11.)
        } else if end==n {4.}else{9.};
        let distance=((capacity-ink)/(block.len().saturating_sub(1).max(1) as f64))
            .min(gap+extra);
        // A single staff reads best on a regular baseline grid. Measure
        // each pair from its own staff lines, preserving ink clearance.
        // On a tight page only spend the space actually left by pagination.
        let mut distances=vec![distance;block.len()];
        if solo && (c.edition.is_some() || part_pitch.is_some()) {
            let pitch=part_pitch.unwrap_or(gap+14.).min(capacity);
            let mut wanted=0.;
            for (extra,pair) in distances.iter_mut().zip(block.windows(2)) {
                let occupied=pair[0].bottom-pair[0].staff+pair[1].staff-pair[1].top;
                *extra=(pitch-occupied-gap).max(0.);
                wanted+=*extra;
            }
            let free=(capacity-ink-gap*(block.len()-1) as f64).max(0.);
            let share=if wanted>free {free/wanted}else{1.};
            for d in &mut distances {*d=gap+*d*share;}
        }
        let mut y=margin;
        if i>0 && !running.is_empty() {
            let size=1.65_f64.min((width-2.*margin)/c.font.width(running,1.,false).max(1.));
            c.text(width*0.5,y+1.6,size,"middle",running);
            y+=headroom;
        }
        for (s,distance) in block.iter().zip(distances) {
            let tx=width*(1.-scale)/2.;
            let ty=y-scale*s.top;
            write!(c.body,r#"<g class="system" data-end="{}" transform="translate({tx:.5} {ty:.5}) scale({scale:.7})">{}</g>"#,s.end,s.body).unwrap();
            y+=scale*(s.bottom-s.top+distance);
        }
        if let Some(text)=footer {
            let size=1.45_f64.min((width-2.*margin-14.)/c.font.width(text,1.,false).max(1.));
            c.text(width*0.5,height-margin-0.65,size,"middle",text);
        }
        if end<n || i>0 || doc.style.contains_key("first-page") {
            let (x,anchor)=if page%2==1 {(width-margin,"end")}else{(margin,"start")};
            c.text(x,height-margin-0.65,1.9,anchor,&page.to_string());
        }
        if c.missing.is_some() {return Err("Glifo mancante in intestazione, piè di pagina o numero".into());}
        pages.push(c.finish(width,height,mm));
        c.body.clear();
        i=end;
    }
    Ok(pages)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn turn_counts_silence_on_both_sides_at_tempo() {
        let doc=crate::parse("Q: 120\nC4 z4 | z4 C4 |]").unwrap();
        assert_eq!(turn_cost(&doc,1,false),0.);
        let fast=crate::parse("Q: 240\nC4 z4 | z4 C4 |]").unwrap();
        assert_eq!(turn_cost(&fast,1,false),0.5);
        assert!(turn_cost(&doc,1,true)>turn_cost(&fast,1,false));
    }
}
