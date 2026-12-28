//! Draw children before parents. An uninterrupted beam defines the outside
//! span already, but the boundary of each subgroup needs an explicit bracket.
use super::*;

impl Canvas {
    pub(super) fn nested_tuplets(&mut self, events:&[Event], xs:&[f64], top:f64) {
        for (i,e) in events.iter().enumerate() {
            for &(n,len) in &e.nested {
                let j=i+1-len;
                let group=&events[j..=i];
                let complete=!events[j].beam_previous &&
                    !events.get(i+1).is_some_and(|e|e.beam_previous) &&
                    group[1..].iter().all(|e|e.beam_previous);
                let mut first=j;
                while first>0 && events[first].beam_previous {first-=1;}
                let mut end=i+1;
                while end<events.len() && events[end].beam_previous {end+=1;}
                let up=beams::stems_up(&events[first..end]);
                let sign=if up {-1.}else{1.};
                let offset=if group[1..].iter().all(|e|e.beam_previous) {-sign*self.stem_offset()}else{0.};
                let (a,b)=(xs[j]+offset-0.42,xs[i]+offset+0.42);
                let center=(a+b)*0.5;
                let (high,low)=self.profile.range(a,b);
                let y=if up {high.min(top)-0.52}else{low.max(top+4.)+1.62};
                write!(self.body,r#"<g class="nested-tuplet" data-count="{n}">"#).unwrap();
                self.tuplet_number(center,y,n);
                if !complete {
                    let rise=((music::bounds(e).0-music::bounds(&group[0]).0)*0.15).clamp(-0.52,0.52);
                    let axis=|x:f64|y-0.62+(x-center)*rise/(b-a);
                    for (edge,inner) in [(a,center-0.85),(b,center+0.85)] {
                        self.line(edge,axis(edge),inner,axis(inner),0.12);
                        self.line(edge,axis(edge),edge,axis(edge)-sign*0.47,0.12);
                    }
                }
                self.body.push_str("</g>");
            }
        }
    }
}
