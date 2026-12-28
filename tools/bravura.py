"""Rebuild the music tables from the supplied Bravura OTF with fontTools."""
import sys
from pathlib import Path
from fontTools.ttLib import TTFont
from fontTools.pens.svgPathPen import SVGPathPen
from fontTools.pens.boundsPen import BoundsPen

root=Path(__file__).resolve().parents[1]/'assets'
font=TTFont(sys.argv[1])
assert font['head'].unitsPerEm==1000 and font['name'].getDebugName(1)=='Bravura'
glyphs=font.getGlyphSet()
cmap=font.getBestCmap()
def glyph(code):
    g=glyphs[cmap[code]]
    p=SVGPathPen(glyphs)
    g.draw(p)
    box=BoundsPen(glyphs)
    g.draw(box)
    l,b,r,t=box.bounds
    return (f'{code:X}',g.width,p.getCommands()),(l/250,-t/250,r/250,-b/250)
codes=[int(line.split()[0],16) for line in (root/'smufl.tsv').read_text().splitlines()]
marks=[0xe524,0xe525,0xe4a0,0xe4a4,0xe4a6,0xe4ac,0xe4c0,0xe568,0xe56d,0xe610,0xe612,
       0xe52a,0xe52b,0xe52c,0xe52d,0xe52f,0xe530,0xe535,0xe536]
with (root/'smufl.tsv').open('w') as paths, (root/'ink.tsv').open('w') as ink:
    for code in codes:
        data,box=glyph(code)
        print(*data,sep='\t',file=paths)
        print(data[0],*(f'{v:.5f}' for v in box),sep='\t',file=ink)
with (root/'marks.tsv').open('w') as f:
    for code in marks:
        data,box=glyph(code)
        print(*data,*box,sep='\t',file=f)
