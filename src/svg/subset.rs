//! WOFF 1.0, uncompressed tables. Input is the compile-time pack generated
//! by tools/pack_text.py, never user-supplied font bytes. Outlines are simple
//! glyphs so no composite component can pull in unrelated characters.
use std::collections::{BTreeMap,BTreeSet};

type Tables = BTreeMap<[u8;4],Vec<u8>>;
pub(super) struct Pack {
    tables: Tables,
    glyphs: BTreeMap<u16,&'static [u8]>,
}

fn pad(b:&mut Vec<u8>) { b.resize(b.len().next_multiple_of(4),0); }
fn word(b:&[u8])->u16 { u16::from_be_bytes(b[..2].try_into().unwrap()) }
fn put(b:&mut [u8],i:usize,n:u16) { b[i..i+2].copy_from_slice(&n.to_be_bytes()); }
fn sum(b:&[u8])->u32 {
    b.chunks(4).fold(0u32,|s,chunk|{
        let mut bytes=[0;4];
        bytes[..chunk.len()].copy_from_slice(chunk);
        s.wrapping_add(u32::from_be_bytes(bytes))
    })
}

// Format 4, one delta segment for each contiguous run of BMP characters.
fn cmap(chars:&BTreeSet<u16>)->Vec<u8> {
    let mut runs=Vec::<(u16,u16,u16)>::new();
    for (i,&ch) in chars.iter().enumerate() {
        if let Some((_,end,_))=runs.last_mut() {
            if ch==*end+1 { *end=ch; continue; }
        }
        runs.push((ch,ch,(i as u16+1).wrapping_sub(ch)));
    }
    runs.push((65535,65535,1));
    let n=runs.len() as u16;
    let log=n.ilog2() as u16;
    let search=2<<log;
    let mut data=vec![0,1,3,1,0,12,4,16+8*n,0,2*n,search,log,2*n-search];
    data.extend(runs.iter().map(|r|r.1));
    data.push(0);
    data.extend(runs.iter().map(|r|r.0));
    data.extend(runs.iter().map(|r|r.2));
    data.resize(data.len()+runs.len(),0);
    data.into_iter().flat_map(u16::to_be_bytes).collect()
}

impl Pack {
    pub fn new(mut bytes:&'static [u8])->Self {
        let mut tables=Tables::new();
        for _ in 0..6 {
            let len=u32::from_be_bytes(bytes[4..8].try_into().unwrap()) as usize;
            tables.insert(bytes[..4].try_into().unwrap(),bytes[8..8+len].to_vec());
            bytes=&bytes[8+len..];
        }
        let mut glyphs=BTreeMap::new();
        while !bytes.is_empty() {
            let end=8+word(&bytes[6..]) as usize;
            glyphs.insert(word(bytes),&bytes[2..end]);
            bytes=&bytes[end..];
        }
        Self{tables,glyphs}
    }

    pub fn encode(&self, fallback:&Self, chars:BTreeSet<u16>)->String {
        let mut tables=self.tables.clone();
        let mut glyf=Vec::new();
        let mut loca=Vec::new();
        let mut hmtx=Vec::new();
        let count=chars.len() as u16+1;
        let mut points=0;
        let mut contours=0;
        let mut max_width=0;
        for code in std::iter::once(0).chain(chars.iter().copied()) {
            let data=self.glyphs.get(&code).or_else(||fallback.glyphs.get(&code)).unwrap();
            max_width=max_width.max(word(data));
            hmtx.extend_from_slice(&data[..4]);
            let outline=&data[6..];
            if !outline.is_empty() {
                let paths=word(outline);
                contours=contours.max(paths);
                points=points.max(1+word(&outline[8+2*paths as usize..]));
            }
            loca.extend((glyf.len() as u32).to_be_bytes());
            glyf.extend_from_slice(outline);
            pad(&mut glyf);
        }
        loca.extend((glyf.len() as u32).to_be_bytes());
        tables.insert(*b"glyf",glyf);
        tables.insert(*b"loca",loca);
        tables.insert(*b"hmtx",hmtx);
        tables.insert(*b"cmap",cmap(&chars));
        let head=tables.get_mut(b"head").unwrap();
        head[8..12].fill(0);
        put(head,50,1);
        let maxp=tables.get_mut(b"maxp").unwrap();
        put(maxp,4,count);
        put(maxp,6,points);
        put(maxp,8,contours);
        let hhea=tables.get_mut(b"hhea").unwrap();
        put(hhea,10,max_width);
        put(hhea,34,count);
        let os=tables.get_mut(b"OS/2").unwrap();
        put(os,64,*chars.first().unwrap());
        put(os,66,*chars.last().unwrap());
        base64(&woff(tables))
    }
}

fn woff(tables:Tables)->Vec<u8> {
    let n=tables.len() as u16;
    let log=n.ilog2() as u16;
    let search=16<<log;
    let mut sfnt=vec![0,1,0,0];
    for v in [n,search,log,16*n-search] {sfnt.extend(v.to_be_bytes());}
    let mut offset=12+16*n as u32;
    let mut out=vec![0u8;44];
    out[..8].copy_from_slice(b"wOFF\0\x01\0\0");
    put(&mut out,12,n);
    put(&mut out,20,1);
    let mut payload=Vec::new();
    let mut adjustment=0;
    for (tag,table) in tables {
        let len=table.len() as u32;
        let loc=44+20*n as u32+payload.len() as u32;
        let checksum=sum(&table);
        sfnt.extend(tag);
        for v in [checksum,offset,len] {sfnt.extend(v.to_be_bytes());}
        out.extend(tag);
        for v in [loc,len,len,checksum] {out.extend(v.to_be_bytes());}
        if &tag==b"head" {adjustment=payload.len()+8;}
        payload.extend(table);
        pad(&mut payload);
        offset+=len.next_multiple_of(4);
    }
    let fix=0xb1b0afbAu32.wrapping_sub(sum(&sfnt)).wrapping_sub(sum(&payload));
    payload[adjustment..adjustment+4].copy_from_slice(&fix.to_be_bytes());
    out.extend(payload);
    let length=out.len() as u32;
    out[8..12].copy_from_slice(&length.to_be_bytes());
    out[16..20].copy_from_slice(&offset.to_be_bytes());
    out
}

fn base64(bytes:&[u8])->String {
    const ABC:&[u8]=b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    let mut out=String::with_capacity(bytes.len().div_ceil(3)*4);
    for chunk in bytes.chunks(3) {
        let mut buf=[0;4];
        buf[1..=chunk.len()].copy_from_slice(chunk);
        let bits=u32::from_be_bytes(buf);
        for i in 0..4 {
            out.push(if i>chunk.len() {'='} else {ABC[((bits>>(18-6*i))&63) as usize] as char});
        }
    }
    out
}
