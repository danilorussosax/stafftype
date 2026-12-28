//! Vertical envelopes in staff coordinates, positive y downwards.
//! An interval boundary is always an ink edge, never a sampling grid.
use std::collections::BTreeSet;

#[derive(Default)]
pub(super) struct Skyline(Vec<[f64;4]>);

impl Skyline {
    pub fn from_boxes(rects: Vec<[f64;4]>, padding: f64) -> Self {
        // Sorting by height lets us use integer ranks in the active set.
        let mut boxes: Vec<_> = rects.into_iter().flat_map(|[x,t,r,b]| [[x,t,r,t],[x,b,r,b]]).collect();
        boxes.sort_unstable_by(|a,b| a[1].total_cmp(&b[1]));
        let mut edges = Vec::with_capacity(2 * boxes.len());
        for (rank, b) in boxes.iter().enumerate() {
            if b[2]+padding <= b[0]-padding { continue; }
            edges.push((b[0]-padding,rank,true));
            edges.push((b[2]+padding,rank,false));
        }
        edges.sort_unstable_by(|a,b| a.0.total_cmp(&b.0));
        let mut active: BTreeSet<usize> = BTreeSet::new();
        let mut spans: Vec<[f64;4]> = Vec::new();
        let mut start = 0.;
        for (x,id,begin) in edges {
            if start < x && let Some(&highest) = active.first() {
                let top = boxes[highest][1];
                let bottom = boxes[*active.last().unwrap()][1];
                if let Some(prev) = spans.last_mut()
                    && prev[2] == start && prev[1] == top && prev[3] == bottom {
                    prev[2] = x;
                } else {
                    spans.push([start,top,x,bottom]);
                }
            }
            if begin { active.insert(id); } else { active.remove(&id); }
            start = x;
        }
        Self(spans)
    }

    // Average protrusion into the channel. The hard maximum below
    // remains authoritative for a single high note or narrow articulation.
    pub fn pressure(&self, lower:&Self)->f64 {
        let mut area=0.;
        let mut length=0.;
        let (mut i,mut j)=(0,0);
        while i<self.0.len() && j<lower.0.len() {
            let (a,b)=(self.0[i],lower.0[j]);
            let dx=(a[2].min(b[2])-a[0].max(b[0])).max(0.);
            area+=dx*((a[3]-4.06).max(0.)+(-0.06-b[1]).max(0.)).min(6.);
            length+=dx;
            if a[2]<=b[2] {i+=1;}
            if b[2]<=a[2] {j+=1;}
        }
        if length>0. {area/length}else{0.}
    }

    pub fn separation(&self, lower: &Self, gap: f64) -> f64 {
        let (mut i, mut j) = (0,0);
        let mut distance = 0_f64;
        while i < self.0.len() && j < lower.0.len() {
            let (a,b) = (self.0[i],lower.0[j]);
            if a[0] < b[2] && b[0] < a[2] {
                distance = distance.max(a[3]-b[1]+gap);
            }
            if a[2] <= b[2] { i+=1; }
            if b[2] <= a[2] { j+=1; }
        }
        distance
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn disjoint_extremes_do_not_stack() {
        let make = |x| Skyline::from_boxes(vec![[0.,0.,20.,4.],[x,-6.,x+1.,10.]],0.2);
        assert_eq!(make(1.).separation(&make(10.),1.),11.);
        assert_eq!(make(1.).separation(&make(2.3),1.),17.);
    }
    #[test]
    fn sweep_agrees_with_pairwise_clearance() {
        for k in 0..24 {
            let boxes = |seed| (0..35).map(|i| {
                let x = ((i*13+seed)%29) as f64;
                let y = ((i*17+seed)%11) as f64;
                [x,y,x+0.001+(i%4) as f64,y+1.+(i%7) as f64]
            }).collect::<Vec<_>>();
            let (a,b) = (boxes(k),boxes(2*k+3));
            let mut reference = 0_f64;
            for u in &a { for v in &b {
                if u[0]<v[2] && v[0]<u[2] { reference=reference.max(u[3]-v[1]+1.); }
            }}
            assert_eq!(Skyline::from_boxes(a,0.).separation(&Skyline::from_boxes(b,0.),1.),reference);
        }
    }
}

#[cfg(test)]
mod studio_tests {
    use super::*;
    #[test]
    fn long_obstacles_add_more_air_at_equal_peak() {
        let make=|extent| Skyline::from_boxes(vec![[0.,0.,30.,4.],[1.,0.,extent,7.]],0.);
        let lower=make(3.);
        assert_eq!(make(4.).separation(&lower,1.),make(24.).separation(&lower,1.));
        assert!(make(4.).pressure(&lower)<make(24.).pressure(&lower));
    }
}
