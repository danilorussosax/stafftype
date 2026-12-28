//! Stem direction and beam fitting in staff spaces. No drawing operations.
use super::{Event, Voice, Pen, music::bounds};

pub(super) fn stems_up(group:&[Event])->bool {
    if let Some((_,up))=group[0].cross {return up;}
    match group[0].voice {Voice::Upper|Voice::Third=>return true,Voice::Lower|Voice::Fourth=>return false,Voice::Single=>{}}

    let (a,b)=group.iter().map(bounds).fold((f64::INFINITY,f64::NEG_INFINITY),
        |(a,b),(hi,lo)|(a.min(hi),b.max(lo)));
    // If outer pitches balance around the middle line, use the
    // centres of all chords in the group as the tie-breaker.
    a+b>4. || (a+b==4. && group.len()>1 && group.iter().map(|e| {
        let (hi,lo)=bounds(e);
        hi+lo-4.
    }).sum::<f64>()>0.)
}

// Work in reflected coordinates with stems pointing up. Estimate the trend
// from all chord edges, then search discrete end-to-end rises and heights.
pub(super) fn beam_profile(group:&[Event],xs:&[f64],up:bool,levels:u32,pen:Pen,editorial:bool)->(f64,f64) {
    let side=if up {1.}else{-1.};
    let edge=|e:&Event| {let (high,low)=bounds(e); if up {high}else{-low}};
    let length=3.45+pen.pitch*levels.saturating_sub(2) as f64;
    let last=group.len()-1;
    let width=xs[last]-xs[0];
    let mid=(xs[last]+xs[0])*0.5;
    let first=edge(&group[0]);
    if width<=0. {
        let shorten=if group[0].voice!=Voice::Single && levels==0 {
            ((side*2.-first)*0.32).clamp(0.,0.95)
        }else{0.};
        return (side*(first-length+shorten).min(side*2.),0.);
    }
    let points:Vec<_>=group.iter().zip(xs).map(|(e,x)|(x-mid,edge(e))).collect();
    let end=points[last].1;
    let mean=points.iter().map(|p|p.0).sum::<f64>()/points.len() as f64;
    let variance=points.iter().map(|p|(p.0-mean).powi(2)).sum::<f64>();
    let trend=points.iter().map(|p|(p.0-mean)*p.1).sum::<f64>()/variance;
    // A held inner edge can mask a turn in the outer melody.
    // Level close chord groups that narrow towards the middle.
    let turn=editorial && (first-end).abs()<=0.5
        && group.iter().all(|e|e.written.len()>1)
        && group.windows(3).any(|g|{
            let other=|e:&Event| {let (high,low)=bounds(e);if up {low}else{high}};
            side*other(&g[1])<(side*other(&g[0])).min(side*other(&g[2]))
        });
    let flat=first==end || turn || points.iter().any(|p|p.1<first.min(end));
    let contour=(0.7*(end-first)+0.3*trend*width)*(end-first).signum();
    // A close pair needs a finer angle grid. Permit more vertical
    // travel on wide leaps so that the outer stems stay in proportion.
    let repeated=editorial && points.iter().all(|p|p.1==first || p.1==end);
    let pair=(last==1 || repeated) && contour<=0.5;
    let cap=(1.25+0.5*(contour-2.5).max(0.)).min(2.);
    let target=if flat {0.}else if pair {0.1875}
        else {(0.57*contour).clamp(0.25,cap).min(width*0.26)};
    // If even a normal-length stem cannot reach the middle line,
    // a steep beam exaggerates the gap. Dampen only that excess.
    let excess=(first.max(end)-side*2.-length).max(0.);
    let target=if editorial {target/(1.+0.85*excess*excess)}else{target};
    let mut best=(f64::INFINITY,0.,0.);
    for step in 0..=16 {
        let rise=step as f64/if pair {16.}else{8.};
        if (flat && step>0) || rise>cap || rise>width*0.26 {break;}
        let slope=rise*(end-first).signum()/width;
        let ceiling=points.iter().map(|&(x,y)|y-length-slope*x)
            .fold(side*2.-0.5*rise,f64::min);
        for n in 0..=6 {
            let outer=ceiling-n as f64/16.;
            let mut cost=5.*(rise-target).powi(2);
            for &(x,y) in &points {
                let extra=y-outer-slope*x-length;
                cost+=0.24*extra.powi(2)/points.len() as f64;
            }
            // Avoid narrow white slits at either end of each beam level.
            for x in [-width/2.,width/2.] {
                for level in 0..levels {
                    let center=side*(outer+slope*x+if pen.beam==0.5 {0.23} else {pen.beam/2.}+pen.pitch*level as f64);
                    if (0.0..=4.0).contains(&center.round()) {
                        let d=(center-center.round()).abs();
                        cost+=7.*(0.13-(d-0.31).abs()).max(0.).powi(2);
                    }
                }
            }
            if cost<best.0 {best=(cost,side*outer,side*slope);}
        }
    }
    (best.1,best.2)
}

