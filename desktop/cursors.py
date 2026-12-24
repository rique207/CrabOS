"""Build native Xcursor themes with explicit hotspots at every scale."""
from pathlib import Path
import tempfile, subprocess, sys
root=Path(sys.argv[1])
shapes={
"CrabArrow":(5,3,'''<path d="M5 4 Q4.8 2.8 6.1 3.6 L25.4 18.2 Q26.7 19.5 24.9 19.7 L17.5 19.8 L21.5 27 Q22 28 20.7 28.7 L18.2 29.7 Q17.2 30 16.7 29 L12.4 21.3 L7.2 26 Q5.6 27.1 5.5 25 Z" fill="#191c24" stroke="white" stroke-width="1.85" stroke-linejoin="round"/>
<path d="M8.2 9.5 L15 14.8" stroke="#ff903f" stroke-linecap="round" stroke-width="2.4"/>'''),
"CrabDot":(16,16,'''<circle cx="16" cy="16" r="7.5" fill="#151923" stroke="white" stroke-width="2"/><circle cx="16" cy="16" r="4.3" fill="#ff8b38"/>''')}
with tempfile.TemporaryDirectory() as tmp:
    for name,(x,y,shape) in shapes.items():
        dest=root/'usr/share/icons'/name
        curs=dest/'cursors'
        curs.mkdir(parents=True,exist_ok=True)
        (dest/'index.theme').write_text(f"[Icon Theme]\nName={name}\nInherits=Adwaita\n")
        source=Path(tmp)/'cursor.svg'
        source.write_text(f'<svg xmlns="http://www.w3.org/2000/svg" width="32" height="32" viewBox="0 0 32 32">{shape}</svg>')
        entries=[]
        for n in (24,28,32,40,48,64,80,96):
            png=Path(tmp)/f'{n}.png'
            subprocess.run(['rsvg-convert','-w',str(n),'-h',str(n),'-o',str(png),str(source)],check=True)
            entries.append(f'{n} {round(n*x/32)} {round(n*y/32)} {png}')
            if n==48: (root/f'usr/share/crabos/{name}.png').write_bytes(png.read_bytes())
        cfg=Path(tmp)/'cursor.conf'
        cfg.write_text('\n'.join(entries)+'\n')
        subprocess.run(['xcursorgen',str(cfg),str(curs/'left_ptr')],check=True)
        for alias in ['default','arrow','top_left_arrow','left-arrow','right_ptr']:
            (curs/alias).symlink_to('left_ptr')
