//! A column prefix is a sum of continuous piecewise-linear responses.
//! Shared knots allow constant-time addition and inversion, even during
//! the search over possible line endings. Pressure 1 is the natural width.
#[derive(Clone, Copy, Default, Debug)]
pub(super) struct Space {
    pub fixed: f64,
    tight: f64,
    moderate: f64,
    natural: f64,
    expansion: f64,
}

impl Space {
    pub fn rigid(width: f64) -> Self {
        Self { fixed: width, tight: width, moderate: width, natural: width, expansion: 0. }
    }

    pub fn interval(minimum: f64, rhythm: f64, spring: f64) -> Self {
        // Wider-than-rhythmic groups resist expansion and reach their
        // physical stop earlier under compression.
        let excess = (minimum-rhythm).max(0.);
        let travel = if excess <= 0.65 {
            (spring-excess).max(0.20)
        } else {
            spring*rhythm/minimum
        };
        let natural = minimum+travel;
        let stop = if excess > 0.65 {0.5} else if excess > 0.1 {0.25} else {0.};
        let at = |p:f64| minimum+travel*(p-stop).max(0.)/(1.-stop);
        Self {
            fixed: minimum, tight: at(0.25), moderate: at(0.5), natural,
            expansion: spring/(1.+excess/rhythm),
        }
    }

    // A compact part should retain the pulse across unequal durations.
    // Once a gap reaches its ink minimum the other gaps can still shrink.
    pub fn proportional(&mut self) {
        self.moderate=(0.72*self.natural).max(self.fixed);
        self.tight=self.tight.min(self.moderate);
    }

    pub fn limit_expansion(&mut self, cap: f64) {
        self.expansion=self.expansion.min(cap);
    }

    pub fn add(&mut self, other: Self) {
        self.fixed += other.fixed;
        self.tight += other.tight;
        self.moderate += other.moderate;
        self.natural += other.natural;
        self.expansion += other.expansion;
    }

    pub fn at(self, pressure: f64) -> f64 {
        if pressure >= 1. { return self.natural+(pressure-1.)*self.expansion; }
        if pressure >= 0.5 { return self.moderate+(pressure-0.5)*2.*(self.natural-self.moderate); }
        if pressure >= 0.25 { return self.tight+(pressure-0.25)*4.*(self.moderate-self.tight); }
        self.fixed+pressure.max(0.)*4.*(self.tight-self.fixed)
    }

    // Largest pressure satisfying a width limit, including flat stretches.
    pub fn limit(self, width: f64) -> Option<f64> {
        if width < self.fixed { return None; }
        if width >= self.natural {
            return Some(if self.expansion == 0. {f64::INFINITY}
                        else {1.+(width-self.natural)/self.expansion});
        }
        let (a,b,p,step) = if width >= self.moderate {
            (self.moderate,self.natural,0.5,0.5)
        } else if width >= self.tight {
            (self.tight,self.moderate,0.25,0.25)
        } else {
            (self.fixed,self.tight,0.,0.25)
        };
        Some(p+step*(width-a)/(b-a))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn locked_cluster_leaves_compression_to_the_free_interval() {
        let chord=Space::interval(5.,1.5,1.);
        let note=Space::interval(1.5,1.5,1.);
        assert_eq!(chord.at(0.4),5.);
        assert!(note.at(0.4)>1.5);
        let mut line=chord;
        line.add(note);
        assert!(line.limit(6.49).is_none());
        for i in 0..401 {
            let p=i as f64/100.;
            let w=note.at(p)+chord.at(p);
            assert!((line.limit(w).unwrap()-p).abs()<1e-10);
        }
    }
    #[test]
    fn rigid_caption_and_plateau_have_well_defined_limits() {
        assert_eq!(Space::rigid(3.).limit(3.),Some(f64::INFINITY));
        assert_eq!(Space::interval(4.,1.5,1.).limit(4.),Some(0.5));
    }
}
