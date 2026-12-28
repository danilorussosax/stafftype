//! Defer shared beams until the staff baselines have been placed.
use super::*;
use std::collections::BTreeMap;

#[derive(Default)]
pub(super) struct Shared {
    groups:BTreeMap<usize,Vec<Anchor>>,
}
struct Anchor {staff:usize, x:f64, y:f64, levels:u32, up:bool}

impl Shared {
    pub fn register(&mut self,c:&Canvas,staff:usize,e:&Event,x:f64)->Result<(),String> {
        let Some((id,up))=e.cross else {return Ok(())};
        if e.spacer {return Ok(());}
        let (hi,lo)=music::bounds(e);
        self.groups.entry(id).or_default().push(Anchor {
            staff, up, levels:music::figure(e)?.power-2,
            x:x+if up {c.stem_offset()}else{-c.stem_offset()},
            y:if up {lo-0.16}else{hi+0.16},
        });
        Ok(())
    }

    pub fn gap(&self,below:usize)->f64 {
        self.groups.values().filter(|g|g.iter().any(|a|a.staff==below && a.up))
            .map(|g|{
                let mut top=4.0_f64;
                let mut bottom=0.0_f64;
                for a in g {
                    if a.up {bottom=bottom.min(a.y-2.6);}
                    else {top=top.max(a.y+2.6);}
                }
                top-bottom+3.0+f64::from(g[0].levels-1)*0.84
            }).fold(0.,f64::max)
    }

    pub fn draw(self,c:&mut Canvas,staves:&[(f64,String)]) {
        for mut g in self.groups.into_values() {
            g.sort_by(|a,b|a.x.total_cmp(&b.x));
            let (left,right)=(g[0].x,g.last().unwrap().x);
            let mut top=f64::NEG_INFINITY;
            let mut bottom=f64::INFINITY;
            for a in &g {
                let y=staves[a.staff].0;
                if a.up {bottom=bottom.min(y+(a.y-2.6).min(-1.));}
                else {top=top.max(y+(a.y+2.6).max(5.));}
            }
            // Tilt only as far as the two inner stem envelopes permit.
            let span=(right-left).max(0.01);
            let first=&g[0];
            let last=g.last().unwrap();
            let delta=(staves[last.staff].0+last.y)-(staves[first.staff].0+first.y);
            let limit=if g.len()>6 {1.15}else{1.55};
            let rise=(0.18*delta).clamp(-limit,limit);
            let slope=rise.clamp(-span*0.20,span*0.20)/span;
            let axis=|x:f64| (top+bottom)/2.+slope*(x-(left+right)/2.);
            let spread=f64::from(g[0].levels-1)*c.pen.pitch;
            let cap=c.pen.stem/2.;
            c.body.push_str(r#"<g class="cross-staff-beam">"#);
            for a in &g {
                let tip=axis(a.x)+if a.up {-spread/2.}else{spread/2.};
                c.line(a.x,staves[a.staff].0+a.y,a.x,tip,c.pen.stem);
            }
            for level in 0..g[0].levels {
                let dy=f64::from(level)*c.pen.pitch-spread/2.;
                c.beam_segment(left-cap,axis(left-cap)+dy,right+cap,axis(right+cap)+dy);
            }
            c.body.push_str("</g>");
        }
    }
}
