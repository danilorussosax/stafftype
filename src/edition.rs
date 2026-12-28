use crate::{Document,Voice,Instrument,Clef,StaffGroup};
impl Document {
    /// A braced keyboard part is one player's part, even in an orchestra.
    pub fn player_ids(&self)->Vec<&str> {
        let mut ids=Vec::new();
        let mut i=0;
        while i<self.parts.len() {
            if let Some(g)=self.groups.iter().find(|g|g.start==i && g.brace) {
                ids.push(g.name.as_str());
                i=g.end;
            } else {
                ids.push(self.parts[i].id.as_str());
                i=self.staff_end(i);
            }
        }
        ids
    }

    /// Extract a physical staff (including all its voices) or a named family.
    pub fn extract(&self,id:&str)->Result<Self,String> {
        let mut ranges=self.groups.iter().filter(|g|g.name==id).map(|g|(g.start,g.end))
            .chain(self.parts.iter().enumerate().filter(|(_,p)|p.voice.primary() && p.id==id)
                .map(|(i,_)|(i,self.staff_end(i))));
        let (a,b)=ranges.next().ok_or_else(||format!("Parte o gruppo assente: {id}"))?;
        if ranges.next().is_some(){return Err(format!("Identificatore ambiguo: {id}"))}
        let mut d=self.clone();
        d.parts=d.parts.drain(a..b).collect();
        d.groups.retain(|g|g.start>=a && g.end<=b);
        let depth=d.groups.first().map_or(0,|g|g.depth);
        for g in &mut d.groups {g.start-=a;g.end-=a;g.depth-=depth;}
        if d.groups.iter().all(|g|!g.brace) {
            for e in d.parts.iter_mut().flat_map(|p|&mut p.measures).flat_map(|m|&mut m.events) {
                e.cross=None;
            }
        }
        // A conductor's line breaks follow all instruments. An extracted
        // staff must be able to distribute its own rests and short notes.
        if self.parts.len()>d.parts.len() && d.player_ids().len()==1 {
            let editorial=crate::svg::Edition::ALL.iter().any(|e|e.family()==self.style["music-font"]);
            if self.style.get("part-breaks").map_or(editorial,|v|v=="auto") {
                d.style.remove("break-after");
                d.style.remove("page-after");
            }
        }
        if let Some(size)=d.style.get("part-size").cloned() {
            d.style.insert("staff-size".into(),size);
        }
        let label=id.replace('_'," ");
        d.fields.insert("part-label".into(),label.clone());
        d.fields.insert("composer".into(),match d.fields.get("composer"){
            Some(s)=>format!("{s} / {label}"),None=>label
        });
        Ok(d)
    }

    /// Keep each time stream intact. The outer voices get the primary stems.
    pub fn reduction(&self)->Result<Self,String> {
        let mut d=self.clone();
        let n=d.parts.len();
        if !(2..=8).contains(&n){return Err("La riduzione richiede da 2 a 8 voci. Seleziona un gruppo.".into())}
        let register=|p:&crate::Part|{
            let mut rows:Vec<_>=p.measures.iter().flat_map(|m|&m.events)
                .flat_map(|e|&e.sounding).map(|v|v.octave*7+v.step as i32).collect();
            rows.sort_unstable(); rows.get(rows.len()/2).copied().unwrap_or(28)
        };
        d.parts.sort_by_cached_key(|p|-register(p));
        let split=(1..n).filter(|&i|i<=4 && n-i<=4)
            .min_by_key(|&i|(register(&d.parts[i-1])+register(&d.parts[i])-56).abs()+6*(i as i32*2-n as i32).abs()).unwrap();
        for (start,end,clef) in [(0,split,Clef::Treble),(split,n,Clef::Bass)] {
            if end-start>2 {d.parts[start+1..end].rotate_right(1);}
            for (j,p) in d.parts[start..end].iter_mut().enumerate() {
                p.voice=if end-start==1 {Voice::Single}else{[Voice::Upper,Voice::Lower,Voice::Third,Voice::Fourth][j]};
                p.clef=clef;
                if j==0 {p.id=if start==0 {"Destra"}else{"Sinistra"}.into();}
                p.written_fifths=p.concert_fifths;
                for m in &mut p.measures {
                    m.fifths-=p.instrument.fifths();
                    for e in &mut m.events {
                        if let Some((note,sign))=&mut e.grace {
                            *note=note.transpose(p.instrument,-1);
                            if sign.is_some() {
                                if !(-2..=2).contains(&note.alter) {return Err("Alterazione acciaccatura fuori intervallo".into());}
                                *sign=Some([0xe264,0xe260,0xe261,0xe262,0xe263][(note.alter+2) as usize]);
                            }
                        }
                        e.directives.retain(|d|!matches!(d.name.as_str(),"ottava"|"loco"));
                        e.cross=None;
                        e.voice=p.voice;e.clef=clef;e.change=None;e.written.clone_from(&e.sounding);
                    }
                }
                p.instrument=Instrument::Concert;
            }
        }
        d.groups=vec![StaffGroup{name:"Piano".into(),brace:true,depth:0,start:0,end:n}];
        d.concert=true;d.fifths=d.parts[0].concert_fifths;
        d.fields.insert("composer".into(),match d.fields.get("composer"){
            Some(s)=>format!("{s} / Riduzione a due righi"),None=>"Riduzione a due righi".into()
        });
        Ok(d)
    }
}
