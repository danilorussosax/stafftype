//! Resolve a shared beam on two simultaneous, complementary time streams.
use super::*;

pub(super) fn resolve(doc:&mut Document) -> Result<()> {
    for v in 0..doc.parts.len() {
        let pair=doc.groups.iter().any(|g|g.brace && g.start==v && g.end==v+2);
        let (upper,rest)=doc.parts.split_at_mut(v+1);
        for (m,measure) in upper[v].measures.iter_mut().enumerate() {
            let events=&mut measure.events;
            for i in 0..events.len() {
                let Some(k)=events[i].directives.iter().position(|d|d.name=="cross") else {continue};
                let pos=events[i].pos;
                let err=|text:&str| Error::new(pos,"E210",text);
                if !pair {return Err(err("Scrivi @cross sul rigo superiore di una graffa a due righi"));}
                let mark=events[i].directives.remove(k);
                let n=mark.argument.as_deref().unwrap_or("4").parse::<usize>().ok()
                    .filter(|n|(2..=64).contains(n)).ok_or_else(||err("Da 2 a 64 attacchi per travatura"))?;
                let lower=&mut rest[0].measures[m].events;
                let j=lower.iter().position(|e|e.start==events[i].start).unwrap_or(lower.len());
                if i+n>events.len() || j+n>lower.len() {return Err(err("Travatura incompleta nella battuta"));}
                let unit=events[i].nominal;
                if !matches!(unit,Time(1,8|16|32|64|128)) {
                    return Err(err("Usa figure uguali dalla croma alla centoventottesima"));
                }
                let mut hands=0;
                for (a,b) in events[i..i+n].iter_mut().zip(&mut lower[j..j+n]) {
                    if a.start!=b.start || a.spacer==b.spacer {
                        return Err(err("A ogni attacco indica x sull’altro rigo"));
                    }
                    hands |= if a.spacer {2}else{1};
                    for (e,up) in [(a,false),(b,true)] {
                        if e.cross.is_some() || e.nominal!=unit || e.duration!=unit ||
                           e.written.is_empty()!=e.spacer || e.voice!=Voice::Single {
                            return Err(err("Controlla voci, sovrapposizioni e durate di @cross"));
                        }
                        e.cross=Some((pos.byte,up));
                        e.beam_previous=false;
                    }
                }
                if hands!=3 {return Err(err("La travatura deve usare entrambi i righi"));}
                if let Some(e)=events.get_mut(i+n) {e.beam_previous=false;}
                if let Some(e)=lower.get_mut(j+n) {e.beam_previous=false;}
            }
        }
    }
    Ok(())
}
