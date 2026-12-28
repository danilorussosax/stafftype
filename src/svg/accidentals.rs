use super::*;
use std::collections::HashMap;

pub(super) struct Sign {
    pub code:u32,
    pub row:f64,
    pub above:f64,
    pub below:f64,
    pub offset:f64,
}

#[derive(Default)]
pub(super) struct Stack {
    pub signs:Vec<Sign>,
    pub width:f64,
}

impl Stack {
    pub fn place(canvas:&Canvas, e:&Event, fifths:i32, tied:bool, acc:&mut HashMap<(u8,i32),i32>)
        -> Result<Self,String> {
        let mut stack=Self::default();
        if tied { return Ok(stack); }
        let mut visible=Vec::new();
        for p in &e.written {
            let key=(p.step,p.octave);
            let prior=*acc.get(&key).unwrap_or(&crate::pitch::signature(p.step,fifths));
            if p.alter!=prior {
                acc.insert(key,p.alter);
                visible.push(*p);
            }
        }
        // Use the selected font’s actual ink extents and advances.
        // Reuse a column only when its last symbol clears the next by 0.24.
        visible.sort_by_key(|p|-(7*p.octave+p.step as i32));
        let mut columns:Vec<(f64,f64)>=Vec::new();
        let mut widths=Vec::new();
        for p in visible {
            if !(-2..=2).contains(&p.alter) {
                return Err("Alterazione oltre il doppio diesis o bemolle".into());
            }
            let code = [0xe264,0xe260,0xe261,0xe262,0xe263][(p.alter+2) as usize];
            let width = canvas.glyphs[&code].0;
            let [left,top,right,below] = canvas.bounds[&code];
            // Protect overhangs as well as advance widths. Interval
            // partitioning requires the actual top edge as sorting key.
            let ink=canvas.studio && canvas.hn_curves;
            let bearing=if ink {left.min(0.)}else{0.};
            let width=if ink {width.max(right)-bearing}else{width};
            let above = -top;
            let row=e.clef.row(p);
            stack.signs.push(Sign{code,row,above,below,offset:width+bearing});
            widths.push(width);
        }
        let mut order:Vec<_>=(0..stack.signs.len()).collect();
        if canvas.studio && canvas.hn_curves {
            order.sort_by(|&i,&j|{
                let edge=|i:usize|stack.signs[i].row-stack.signs[i].above;
                edge(i).total_cmp(&edge(j))
            });
        }
        let mut slots=vec![0;order.len()];
        for i in order {
            let Sign{row,above,below,..}=stack.signs[i];
            let width=widths[i];
            let k=columns.iter().position(|&(bottom,_)|bottom+0.24<=row-above)
                .unwrap_or(columns.len());
            if k==columns.len() {columns.push((0.,0.));}
            columns[k]=(row+below,columns[k].1.max(width));
            slots[i]=k;
        }
        // Keep the outer voices close to a dense chord. Move whole
        // columns so that shared signs retain their vertical clearance.
        let n=columns.len();
        for k in 0..n {
            let idx=if n<4 {k} else if k%2==0 {k/2} else {n-1-k/2};
            let gap=if n>=4 && k>0 {0.16} else {0.24};
            let w=&mut columns[idx].1;
            let prior=stack.width;
            stack.width+=*w+gap;
            *w=prior+gap;
        }
        for (sign,index) in stack.signs.iter_mut().zip(slots) {
            sign.offset+=columns[index].1;
        }
        Ok(stack)
    }
}
