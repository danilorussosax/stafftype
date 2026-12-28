//! Engraving choices in staff spaces. The font family is the single source
//! of truth for both the outlines and the pen used for geometric elements.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Edition { Print, Screen, Historical, Vintage }

#[derive(Clone, Copy)]
pub(super) struct Pen {
    pub staff: f64,
    pub bar: f64,
    pub arc: Option<(f64,f64)>,
    pub stem: f64,
    pub ledger: f64,
    pub beam: f64,
    pub pitch: f64,
    pub hairpin: f64,
}

impl Edition {
    pub const ALL: [Self; 4] = [Self::Print, Self::Screen, Self::Historical, Self::Vintage];

    pub fn family(self) -> &'static str {
        match self {
            Self::Vintage => "Stafftype Vintage",
            Self::Print => "Stafftype Print",
            Self::Screen => "Stafftype Screen",
            Self::Historical => "Stafftype Historical",
        }
    }

    pub fn parse(name: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|e| e.family().rsplit(' ').next().unwrap().eq_ignore_ascii_case(name))
    }

    pub(super) fn pen(edition: Option<Self>, classica: bool) -> Pen {
        let (staff, stem, ledger, beam, pitch, hairpin) = match edition {
            Some(Self::Print | Self::Vintage) => (0.137, 0.130, 0.160, 0.46, 0.75, 0.115),
            Some(Self::Screen) => (0.125, 0.140, 0.165, 0.46, 0.80, 0.130),
            Some(Self::Historical) => (0.148, 0.145, 0.180, 0.49, 0.80, 0.132),
            None => (if classica {0.137} else {0.12}, 0.13, 0.16, 0.5, 0.75, 0.12),
        };
        Pen { staff, stem, ledger, beam, pitch, hairpin,bar:0.16,arc:None }
    }
}

impl Pen {
    /// Optional stroke and clearance settings from the paired vector studies.
    /// The music font and glyph outlines remain independently selectable.
    pub fn weight(mut self, name:Option<&str>)->Self {
        let Some(name)=name else {return self;};
        let light=name=="light";
        self.staff=if light {0.08}else{0.12};
        self.stem=self.staff;
        self.bar=if light {0.10}else{0.16};
        self.beam=0.50;
        self.arc=Some(if light {(0.05,0.26)}else{(0.10,0.24)});
        self
    }
}
