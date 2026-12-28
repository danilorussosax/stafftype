use super::*;

// In staff spaces, the visible weight is the width of the outline pen
// plus the vertical gap between the two cubics. Keep that gap independent
// of the size of the typeface and of the length of the arc.
#[derive(Clone,Copy)]
struct Nib { pen:f64, center:f64 }

impl Nib {
    fn for_canvas(c:&Canvas)->Option<Self> {
        if let Some((pen,center))=c.pen.arc {return Some(Self{pen,center});}
        if !c.hn_curves {return None;}
        Some(match c.edition? {
            Edition::Print|Edition::Vintage=>Self{pen:0.035,center:0.186},
            Edition::Screen=>Self{pen:0.045,center:0.200},
            Edition::Historical=>Self{pen:0.041,center:0.205},
        })
    }

    fn ink(self)->f64 {self.center-self.pen}
}

// A cut through a long phrase retains the full body at the margin.
// Equal offsets on the two adjacent controls keep BOTH edges horizontal.
// The weights of a cubic at its midpoint are [1,3,3,1]/8.
fn separation(thickness:f64, incoming:bool, outgoing:bool, nib:Option<Nib>)->[f64;4] {
    let edge=if let Some(n)=nib {n.ink()}else{thickness};
    let (a,b)=if nib.is_some() {
        (if incoming {edge}else{edge*4./3.}, if outgoing {edge}else{edge*4./3.})
    }else{(edge,edge)};
    [if incoming {edge}else{0.},a,b,if outgoing {edge}else{0.}]
}

// Coordinates are in staff spaces. Smaller y means higher on the page.
// Store the clearance profile until the entire phrase segment is known.
#[derive(Default)]
pub(super) struct Phrase {
    pub entry: Option<f64>,
    pub below: bool,
    pub limits: Vec<(f64,f64)>,
}

pub(super) fn cubic(y: [f64;4], t: f64) -> f64 {
    let u=1.-t;
    u*u*u*y[0]+3.*u*t*(u*y[1]+t*y[2])+t*t*t*y[3]
}

// Shorter handles give the arc a clear takeoff and a flatter crown on long spans.
// Invert the horizontal cubic once for every obstacle, outside the scoring loop.
pub(super) fn arm(width:f64)->f64 { (0.28-width*0.005).clamp(0.135,0.255) }

fn parameter(fraction:f64,handles:[f64;2])->f64 {
    if fraction<=0. {return 0.;}
    if fraction>=1. {return 1.;}
    let (mut lo,mut hi)=(0.,1.);
    for _ in 0..32 {
        let t=(lo+hi)*0.5;
        if cubic([0.,handles[0],1.-handles[1],1.],t)<fraction {lo=t;} else {hi=t;}
    }
    (lo+hi)*0.5
}

fn staff_cost(y:f64)->f64 {
    if !(0.0..=4.0).contains(&y.round()) {return 0.;}
    ((0.215-(y-y.round()).abs()).max(0.)/0.215).powi(2)
}

// Exact maximum signed distance to the chord. The derivative of the
// perpendicular projection is quadratic, including for asymmetric arcs.
fn arch_height(width:f64, handles:[f64;2], y:[f64;4])->f64 {
    let [l,r]=handles;
    let [a,b,c,d]=y;
    let u=a+l*(d-a)-b;
    let v=d-r*(d-a)-c;
    if u<=0. && v<=0. {return 0.;}
    let root=(u*u-u*v+v*v).sqrt();
    let t=if u>v { u/(2.*u-v+root) }
          else if v>0. { 1.-v/(2.*v-u+root) } else {return 0.;};
    3.*t*(1.-t)*((1.-t)*u+t*v)*width/width.hypot(d-a)
}

impl Phrase {
    // Tilt both shoulders with the chord between musical tips. The higher
    // end needs a longer horizontal approach than the lower one.
    fn handles(&self,width:f64,outgoing:bool,editorial:bool)->[f64;2] {
        let handle=(0.245-width*0.007).clamp(0.09,0.225);
        if self.entry.is_some() || outgoing {return [handle;2];}
        // Open the shoulder of a close pair so that the tangent leaves
        // the note obliquely even when the interval is large.
        let close=if editorial {((6.-width)/4.).clamp(0.,1.)}else{0.};
        let handle=handle+0.09*close;
        let delta=self.limits.last().unwrap().1-self.limits[0].1;
        let tilt=(0.19*delta/width).clamp(-0.09,0.09)*(1.-0.5*close);
        [(handle+tilt).max(0.085),(handle-tilt).max(0.085)]
    }

    fn fit(&self,x:f64,end:f64,outgoing:bool,hn:bool,studio:bool,nib:Option<Nib>)->[f64;4] {
        let width=end-x;
        let handles=self.handles(width,outgoing,nib.is_some());
        let [lh,rh]=handles;
        let incoming=self.entry.is_some();
        let axis=if self.below {-1.}else{1.};
        let offsets=separation(0.20,incoming,outgoing,nib);
        let rim=nib.map_or(0.,|n|n.pen*0.5);
        let peak=self.limits.iter().map(|p|p.1).fold(f64::INFINITY,f64::min);
        // Short slurs need a clear lift. For longer phrases the shoulders
        // spread horizontally and the preferred rise approaches a ceiling.
        let ideal=if studio && hn && !incoming && !outgoing {
            // Large melodic intervals need more shoulder at equal span.
            let tilt=(self.limits.last().unwrap().1-self.limits[0].1).abs()/width;
            let factor=if nib.is_some() {0.438}else{0.445};
            (factor*width.sqrt()+0.68*tilt.min(0.55)).clamp(0.64,2.38)
        } else if hn && !incoming && !outgoing {
            // Let long phrases rise over the inner voices while preserving short slurs.
            (0.40*width.sqrt()+0.030*(width-9.).max(0.)).clamp(0.65,2.60)
        } else if width<=7. {(0.375*width.sqrt()).max(0.67)}
            else {0.992+0.49*(1.-(-(width-7.)/12.).exp())};
        // On very short spans cap the preferred arch, never the clearance
        // required by an obstacle. A system cut retains its own tangent.
        let ideal=if nib.is_some() && !incoming && !outgoing {
            ideal.min((0.17+0.23*width).max(0.46))
        }else{ideal};
        // Estimate how close each tip can stay to the written note given
        // the obstacles on its own shoulder. Avoid moving the opposite
        // endpoint to compensate for a high articulation or tuplet.
        let shoulder=|tip:f64,base:f64|self.limits.iter().fold(base,|v,&(at,limit)|
            v.min(limit+0.52*(at-tip).abs()));
        // The margin continues the local contour. A distant peak should
        // not raise the whole break. Reserve a shallow approach at the cut.
        let margin=|tip:f64|self.limits.iter().fold(if self.below {-5.5_f64}else{-1.5_f64},
            |v,&(at,limit)|v.min(limit+0.006*(at-tip).powi(2)));
        let base_l=if incoming {margin(x)-if hn && studio {offsets[0]}else{0.}}
            else if outgoing {self.limits[0].1}else{shoulder(x,self.limits[0].1)};
        let base_l=base_l-rim;
        let base_r=if outgoing {margin(end)-if hn && studio {offsets[3]}else{0.}}
            else if incoming {self.limits.last().unwrap().1}else{shoulder(end,self.limits.last().unwrap().1)};
        let base_r=base_r-rim;
        let open=incoming || outgoing;
        let direction=if !open && (base_r-base_l).abs()<0.5 {
            self.limits.last().unwrap().1-self.limits[0].1
        }else{base_r-base_l};
        let samples:Vec<_>=self.limits.iter().map(|&(at,limit)| {
            let t=parameter((at-x)/width,handles);
            // Fit the painted inner boundary, not just the outer cubic.
            let inset=if hn && studio {
                cubic(offsets,t)+rim
            }else{0.};
            (t,limit-inset)
        }).collect();

        // All constraints are upper bounds in reflected staff coordinates.
        // Include a guaranteed feasible high arch for very crowded passages.
        let mut best=[peak-0.55,peak-1.6,peak-1.6,peak-0.55];
        if incoming {best[0]=best[1];}
        if outgoing {best[3]=best[2];}
        let mut lowest=f64::INFINITY;
        let steps=[0.,0.125,0.22,0.375,0.5,0.625,0.75,0.875,1.,1.125,1.25,1.5,1.75,2.,2.25,2.5,2.75,3.,3.25,3.5,4.];
        for dl in steps {
            if incoming && dl!=0. {continue;}
            for dr in steps {
                if outgoing && dr!=0. {continue;}
                let left=base_l-dl;
                let right=base_r-dr;
                let delta=right-left;
                // Prefer the written direction when clearing a near-tip obstacle.
                let reversal=if delta*direction<=0. && direction.abs()>0.25 {4.}else{0.};
                // Prefer retaining an exact anchor when two fits are close.
                let displaced=usize::from(dl>0.)+usize::from(dr>0.);
                let tip_cost=reversal+0.35*displaced as f64+(if open {4.}else{2.})*(dl*dl+dr*dr)+2.*(staff_cost(left*axis)+staff_cost(right*axis))
                    +(if open {4.}else{0.15})*((dl-dr).abs()-(base_l-base_r).abs()*0.55).max(0.).powi(2)
                    +1.4*(delta.abs()/width-0.36).max(0.).powi(2);
                if tip_cost>=lowest {continue;}
                for bias in [0.,-0.16,0.16,-0.30,0.30] {
                    let baseline=[left,if incoming {left}else{left+lh*delta},
                        if outgoing {right}else{right-rh*delta},right];
                    let lift=[0.,if incoming {0.}else{1.+bias},if outgoing {0.}else{1.-bias},0.];
                    // Compute the minimum feasible height, independent of input order.
                    let mut required=0_f64;
                    for &(t,limit) in &samples {
                        let excess=cubic(baseline,t)-limit;
                        if excess>1e-9 {
                            required=required.max(excess/cubic(lift,t).max(1e-12));
                        }
                    }
                    // At a margin only one shoulder is free. Its lift is
                    // monotone in the projected height. Find the smallest
                    // feasible lift reaching the desired rise.
                    let preferred=if incoming && outgoing {0.}
                        else if open {
                            let (mut lo,mut hi)=(0.,6.);
                            for _ in 0..12 {
                                let h=(lo+hi)*0.5;
                                let trial=[left,baseline[1]-h*lift[1],baseline[2]-h*lift[2],right];
                                if arch_height(width,handles,trial)<ideal {lo=h;}else{hi=h;}
                            }
                            hi
                        }else{ideal*(4./3.)*width.hypot(delta)/width};
                    for extra in [0.,0.23,0.46] {
                        let h=required.max(preferred)+extra;
                        let a=baseline[1]-h*lift[1];
                        let b=baseline[2]-h*lift[2];
                        if a.min(b) < peak - (if hn {4.4} else {3.1}) {continue;}
                        let y=[left,a,b,right];
                        let slope_l=(a-left)/(lh*width);
                        let slope_r=(right-b)/(rh*width);
                        let slope_m=(b-a)/((1.-lh-rh)*width);
                        // Avoid hooks, reversals, flat tips and needlessly high arches.
                        let bend=(slope_l-slope_m).max(0.)+(slope_m-slope_r).max(0.);
                        // When a tall obstruction lies close to a tip, raising
                        // both ends is preferable to a hook at that tip.
                        let actual=arch_height(width,handles,y);
                        let excess_height=(actual-ideal).max(0.);
                        let shortfall=(ideal-actual).max(0.);
                        let mut cost=tip_cost+(if open {165.}else{260.})*excess_height.powi(2)+35.*shortfall.powi(2)+11.*bias*bias+1.25*(h-preferred).powi(2)
                            +3.5*((slope_l.abs()-1.1).max(0.).powi(2)+(slope_r.abs()-1.1).max(0.).powi(2))
                            +16.*bend.powi(2)+0.30*(slope_l.powi(2)+slope_r.powi(2));
                        if !incoming {cost+=6.*(slope_l+0.12).max(0.).powi(2);}
                        if !outgoing {cost+=6.*(0.12-slope_r).max(0.).powi(2);}
                        if cost>=lowest {continue;}
                        for i in 1..24 {
                            let t=i as f64/24.;
                            let dy=3.*((1.-t).powi(2)*(a-left)+2.*t*(1.-t)*(b-a)+t*t*(right-b));
                            let tangent=dy/(width*3.*(lh*(1.-t).powi(2)+2.*t*(1.-t)*(1.-lh-rh)+rh*t*t));
                            let center=cubic(y,t)+if nib.is_some() {0.5*cubic(offsets,t)}else{0.09};
                            cost+=0.7*staff_cost(axis*center)/(1.+200.*tangent*tangent);
                        }
                        if cost<lowest {best=y;lowest=cost;}
                    }
                }
            }
        }
        best
    }

    pub fn draw(&self, c:&mut Canvas, top:f64, exit:Option<f64>) {
        let x=self.entry.unwrap_or(self.limits[0].0);
        let end=exit.unwrap_or(self.limits.last().unwrap().0);
        if end<=x {return;}
        let axis=if self.below {-1.}else{1.};
        let nib=Nib::for_canvas(c);
        if self.entry.is_some() && exit.is_some() && let Some(n)=nib {
            self.bridge(c,x,end,top,n);
            return;
        }
        let y=self.fit(x,end,exit.is_some(),c.hn_curves,c.studio,nib).map(|v|top+axis*v);
        c.ribbon("slur",x,end,y,self.handles(end-x,exit.is_some(),nib.is_some()),axis*if c.hn_curves {0.20}else{0.16},self.entry.is_some(),exit.is_some());
    }

    // A phrase passing through an entire system needs horizontal cuts on
    // both sides. A single cubic would degenerate to a straight line or an
    // S bend. Two smoothstep cubics share a horizontal tangent at the apex.
    fn bridge(&self,c:&mut Canvas,x:f64,end:f64,top:f64,n:Nib) {
        let axis=if self.below {-1.}else{1.};
        let side=if self.below {"below"}else{"above"};
        let lift=((end-x)*0.032).clamp(0.45,1.12);
        let crest=self.limits.iter().map(|p|p.1).fold(if self.below {-5.5_f64}else{-1.5_f64},f64::min);
        let base=crest-n.ink()-n.pen*0.5;
        let outer=top+axis*base;
        let peak=outer-axis*lift;
        let inset=axis*n.ink();
        let mid=(x+end)*0.5;
        let step=(end-x)/6.;
        let (a,b,d,e)=(x+step,mid-step,mid+step,end-step);
        let (inner,crown)=(outer+inset,peak+inset);
        let pen=n.pen;
        // Exact endpoint extrema on each monotone half.
        let mut last=x;
        let mut y=outer;
        for i in 1..=24 {
            let at=x+(end-x)*i as f64/24.;
            let t=1.-(i as f64/12.-1.).abs();
            let next=outer+(peak-outer)*t*t*(3.-2.*t);
            c.profile.add(last,y.min(next)+inset.min(0.)-pen,at,y.max(next)+inset.max(0.)+pen);
            (last,y)=(at,next);
        }
        write!(c.body,r#"<path class="slur" data-in="true" data-out="true" data-side="{side}" stroke="currentColor" stroke-width="{pen}" stroke-linejoin="round" d="M{x:.3} {outer:.3}C{a:.3} {outer:.3} {b:.3} {peak:.3} {mid:.3} {peak:.3}C{d:.3} {peak:.3} {e:.3} {outer:.3} {end:.3} {outer:.3}L{end:.3} {inner:.3}C{e:.3} {inner:.3} {d:.3} {crown:.3} {mid:.3} {crown:.3}C{b:.3} {crown:.3} {a:.3} {inner:.3} {x:.3} {inner:.3}Z"/>"#).unwrap();
    }
}

impl Canvas {
    pub(super) fn ribbon(&mut self, kind:&str, x:f64, end:f64, y:[f64;4], handles:[f64;2], thickness:f64,
              incoming:bool, outgoing:bool) {
        let [y0,y1,y2,y3]=y;
        let side=if thickness>0. {"above"}else{"below"};
        let x1=x+handles[0]*(end-x);
        let x2=end-handles[1]*(end-x);
        let nib=Nib::for_canvas(self);
        let axis=thickness.signum();
        let gap=separation(thickness.abs(),incoming && kind=="slur",outgoing && kind=="slur",
            nib.filter(|_|kind=="slur"));
        let [z0,z1,z2,z3]=std::array::from_fn(|i|y[i]+axis*gap[i]);
        let pen=if let Some(n)=nib {n.pen}
            else if self.studio && self.hn_curves {0.028+0.009*((end-x)/16.).min(1.)}
            else if kind=="slur" {0.050}else{0.045};
        // The hull of each subdivided cubic bounds the entire painted arc.
        // Store it locally for expression marks above or below the staff.
        let mut segment=([x,x1,x2,end],y);
        let mut inner=[z0,z1,z2,z3];
        let count=if nib.is_some() {((end-x).ceil() as usize).clamp(12,64)}else{12};
        for n in (1..=count).rev() {
            let t=1./n as f64;
            let split=|[a,b,c,d]:[f64;4]|{
                let lerp=|p:f64,q:f64|p+(q-p)*t;
                let (ab,bc,cd)=(lerp(a,b),lerp(b,c),lerp(c,d));
                let (l,r)=(lerp(ab,bc),lerp(bc,cd));
                let v=lerp(l,r);
                ([a,ab,l,v],[v,r,cd,d])
            };
            let (xx,rx)=split(segment.0);
            let (yy,ry)=split(segment.1);
            let outer_min=yy.iter().copied().fold(f64::INFINITY,f64::min);
            let outer_max=yy.iter().copied().fold(f64::NEG_INFINITY,f64::max);
            if nib.is_some() {
                let (zz,rz)=split(inner);
                inner=rz;
                let pad=pen*0.5+0.02;
                self.profile.add(xx[0]-pad,zz.iter().copied().fold(outer_min,f64::min)-pad,
                    xx[3]+pad,zz.iter().copied().fold(outer_max,f64::max)+pad);
            } else {
                let pad=thickness.abs()+0.04;
                self.profile.add(xx[0],outer_min-pad,xx[3],outer_max+pad);
            }
            segment=(rx,ry);
        }
        write!(self.body,r#"<path class="{kind}" data-in="{incoming}" data-out="{outgoing}" data-side="{side}" stroke="currentColor" stroke-width="{pen}" stroke-linejoin="round" d="M{x:.3} {y0:.3}C{x1:.3} {y1:.3} {x2:.3} {y2:.3} {end:.3} {y3:.3}L{end:.3} {z3:.3}C{x2:.3} {z2:.3} {x1:.3} {z1:.3} {x:.3} {z0:.3}Z"/>"#).unwrap();
    }

    pub(super) fn tie_arm(&self,width:f64)->f64 {
        if self.studio && self.hn_curves {
            let arm=(0.30-0.007*width).clamp(0.17,0.29);
            // Preserve a distinct takeoff at very long tied whole notes.
            if self.edition.is_some() {arm.min(4.0/width)}else{arm}
        }
        else if self.hn_curves {(0.255-width*0.003).clamp(0.17,0.25)}else{arm(width)}
    }

    pub(super) fn tie(&mut self, x:f64, top:f64, y:f64, dest:f64, end:f64, dir:f64, incoming:bool, outgoing:bool, group:&[(f64,f64,f64,bool)],
                      shared:&mut Option<(f64,f64)>) -> Option<[f64;4]> {
        if end<=x {return None;}
        // Choose the tip and crown together, including the inside stroke.
        let dense=group.first().is_some_and(|g|g.3);
        // An interrupted value tie is a pair of full arches. Keep its
        // direction at the break, but return to the note row at the margin.
        let width=end-x;
        // Henle sample: centre-line rise around 0.43 sp for a 1.9 sp return,
        // 1.1 sp at 14 and 1.45 sp at 18. The first cubic is the outer edge.
        let open=self.hn_curves && group.len()==1 && (y-2.)*dir>=2. && (dest-2.)*dir>=2.;
        let nib=Nib::for_canvas(self);
        let weight=if dense {0.12}else if let Some(n)=nib {n.ink()*4./3.}
            else if self.hn_curves {0.206}else{0.14};
        let interior=nib.is_some() && group.len()==1 && !open && !incoming && !outgoing && y==dest;
        let long=interior && width>9.;
        let ideal=if open && self.studio {
            // At a cut, keep the outgoing half shallower. A short return
            // retains a distinct curved tip even on a very narrow margin.
            let rise=if outgoing && nib.is_some() {
                // Short exits look too round at the slope of a long tie.
                let f=((width-13.)/3.).clamp(0.,1.);
                width*(0.070+0.006*f*f*(3.-2.*f))
            }else if outgoing {0.074*width}
                else if incoming {0.29+0.07*width}
                else {(0.08*width).max(0.26+0.05*width)};
            rise.clamp(0.32,1.52)+0.375*weight
        } else if long {
            // Let a long interior tie approach the same rise as a free
            // tie. Keep the centre away from staff lines in the search.
            (0.73+0.060*(width-9.)).min(1.48)+0.375*weight
        } else if open {
            (0.30+0.063*width).clamp(0.28,1.58)+0.375*weight
        } else {(0.16+(if group.len()==1 && !incoming && !outgoing {0.25}else{0.215})*width.sqrt()).clamp(0.34,if dense {0.69}else{0.81})};
        let choose=|| {
            let mut best=f64::INFINITY;
            let mut shape=(0.,ideal);
            for shift in [0.,0.05,0.10,0.15,0.20] {
                for delta in [0.,-0.04,0.04,-0.08,0.08,-0.12,0.12] {
                    let delta=if long {delta*2.}else{delta};
                    let rise=(ideal+delta).clamp(0.28,if open || long {1.70}else{0.82});
                    let height=rise-if self.hn_curves {0.375*weight}else if dense {0.039}else{0.047};
                    let penalty=|row:f64,side:f64| {
                        let tip=row+side*shift;
                        let crown=tip+side*height;
                        let mut line_cost=staff_cost(tip)+2.*staff_cost(crown);
                        if interior {
                            // Integrate proximity over both shoulders. Near a
                            // horizontal tangent, crossing ink lingers longer.
                            if (0.0..=4.0).contains(&crown.round()) {
                                let gap=(crown-crown.round()).abs();
                                line_cost+=3.*((0.32-gap).max(0.)/0.32).powi(2);
                            }
                            for k in 1..12 {
                                let t=k as f64/24.;
                                let sample=tip+side*height*4.*t*(1.-t);
                                line_cost+=(0.12+0.65*t)*staff_cost(sample);
                            }
                        }
                        if dense {
                            // A shoulder following a staff line is more ambiguous
                            // than an arc crossing it at a single point.
                            for fraction in [0.51,0.75,0.94] {
                                line_cost+=0.7*staff_cost(tip+side*height*fraction);
                            }
                        }
                        line_cost
                    };
                    // Stacked seconds share the same rise and offset so the arcs
                    // stay parallel even where only one touches a staff line.
                    let lines=if dense {
                        group.iter().map(|&(_,row,side,_)|penalty(row,side)).sum::<f64>()/group.len() as f64
                    } else {penalty(y,dir)};
                    // Account for both shoulders of the ribbon. A short arc must
                    // still leave enough horizontal room for a tapered tip.
                    let steep=(rise/width-0.35).max(0.);
                    let cost=12.*shift*shift+28.*delta*delta+lines+14.*steep*steep;
                    if cost<best {best=cost;shape=(shift,rise);}
                }
            }
            shape
        };
        // Dense chords have a common horizontal extent. Score the whole
        // stack once and reflect the selected shape on either side.
        let (shift,rise)=if dense {*shared.get_or_insert_with(choose)}else{choose()};
        let tip=y+dir*shift;
        let shoulder=tip+dir*rise*4./3.;
        let dy=dest-y;
        let h=self.tie_arm(width);
        let profile=[tip,shoulder+dy*h,shoulder+dy*(1.-h),tip+dy];
        self.ribbon("tie",x,end,profile.map(|v|top+v),[h;2],-dir*weight,incoming,outgoing);
        Some(profile)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn asymmetric_phrase_clears_all_obstacles() {
        let p=Phrase {below:false,entry:None,limits:vec![(0.,-1.),(1.,-2.8),(6.,-1.),(10.,-2.)]};
        let y=p.fit(0.,10.,false,false,false,None);
        assert!(y[0]>y[3],"{y:?}");
        let mut reordered=Phrase{limits:p.limits.clone(),..Default::default()};
        reordered.limits.swap(1,2);
        assert_eq!(y,reordered.fit(0.,10.,false,false,false,None));
        for &(x,limit) in &p.limits { assert!(cubic(y,parameter(x/10.,p.handles(10.,false,false)))<=limit+1e-8); }
    }

    #[test]
    fn continued_phrase_has_horizontal_tangents() {
        let p=Phrase {below:false,entry:Some(0.),limits:vec![(2.,-3.),(5.,-4.),(9.,-1.)]};
        let y=p.fit(0.,10.,true,false,false,None);
        assert_eq!(y[0],y[1]);
        assert_eq!(y[2],y[3]);
    }
}

#[cfg(test)]
mod projection_tests {
    use super::*;
    #[test]
    fn exact_rise_matches_dense_sampling_for_skew_and_open_ends() {
        let w=12_f64;
        for h in [[0.08,0.22],[0.20,0.11]] {
            for y in [[1.,-2.,-3.,-1.],[2.,2.,-4.,-1.],[-1.,-4.,2.,2.],[0.;4]] {
                let sampled=(0..=10000).map(|i|{
                    let t=i as f64/10000.;
                    let x=cubic([0.,h[0],1.-h[1],1.],t);
                    (y[0]+x*(y[3]-y[0])-cubic(y,t))*w/w.hypot(y[3]-y[0])
                }).fold(0.,f64::max);
                assert!((sampled-arch_height(w,h,y)).abs()<1e-6);
            }
        }
    }
}

#[cfg(test)]
mod studio_tests {
    use super::*;
    #[test]
    fn profile_ink_including_pen_clears_obstacles_at_both_ends() {
        let n=Nib{pen:0.045,center:0.200};
        for (incoming,outgoing) in [(false,false),(true,false),(false,true)] {
            let p=Phrase {below:true,entry:incoming.then_some(0.),
                limits:vec![(0.,-5.),(0.4,-5.7),(2.,-7.),(8.,-6.),(11.9,-6.6),(12.,-5.)]};
            let y=p.fit(0.,12.,outgoing,true,true,Some(n));
            let gap=separation(0.20,incoming,outgoing,Some(n));
            for &(x,limit) in &p.limits {
                let t=parameter(x/12.,p.handles(12.,outgoing,true));
                assert!(cubic(y,t)+cubic(gap,t)+n.pen*0.5<=limit+1e-8);
            }
        }
    }

    #[test]
    fn studio_inner_edge_clears_an_asymmetric_obstacle() {
        let p=Phrase {below:true,entry:None,limits:vec![(0.,-5.),(2.,-7.),(8.,-6.),(12.,-5.)]};
        let y=p.fit(0.,12.,false,true,true,None);
        for &(x,limit) in &p.limits {
            let t=parameter(x/12.,p.handles(12.,false,false));
            assert!(cubic(y,t)+0.6*t*(1.-t)<=limit+1e-8);
        }
    }
}
