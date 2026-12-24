"""Remaster only the SHA-pinned 0.1 image. Keep the hybrid boot layout intact."""
import hashlib, mmap, shutil, sys
from pathlib import Path

source, module, target = map(Path, sys.argv[1:])
def check(path, expected):
    digest = hashlib.sha256()
    with path.open('rb') as f:
        for chunk in iter(lambda: f.read(2**20), b''):
            digest.update(chunk)
    if digest.hexdigest() != expected:
        raise ValueError(f'Unexpected SHA-256: {path}')

check(source, '8324d743e0c7de7381a928025591efe9ac13753472986a6c79423e08d9884bcf')
check(module, '74584092b564e9347016acb22c802c6783ce90e2441e2cd639cc4abd86b4d28a')
def both(n):
    return n.to_bytes(4, 'little') + n.to_bytes(4, 'big')

# The original contains two ISO9660 roots (whole disk and partition),
# each with Rock Ridge and Joliet directories. Reuse empty sectors.
files = {73: ('ifcpu64.c32', module.read_bytes()), 21: ('help.cfg', Path('help.cfg').read_bytes()),
         22: ('start.cfg', Path('start.cfg').read_bytes()), 94: ('grub.cfg', Path('grub.cfg').read_bytes()),
         1851: ('isolinux.cfg', Path('isolinux.cfg').read_bytes())}
with source.open('rb') as src, target.open('xb') as dst:
    shutil.copyfileobj(src, dst, 2**20)
with target.open('r+b') as out, mmap.mmap(out.fileno(), 0) as iso:
    for sector, (name, data) in files.items():
        pos = sector * 2048
        if len(data) > 2048 or (sector < 94 and any(iso[pos:pos+2048])):
            raise ValueError(name)
        iso[pos:pos+2048] = data.ljust(2048, b'\0')
    for base, folder, grub, joliet in [(0,41,38,False),(16,51,48,False),(0,60,59,True),(16,69,68,True)]:
        for directory in (folder, grub):
            offset = directory * 2048
            records = []
            i = offset
            while iso[i]:
                r = bytearray(iso[i:i+iso[i]])
                sector = int.from_bytes(r[2:6], 'little') + base
                if sector in (94,1851):
                    r[10:18] = both(len(files[sector][1]))
                records.append(r)
                i += len(r)
            if directory == folder:
                for sector in (21,22,73):
                    name, data = files[sector]
                    r = records[8][:33]
                    r[2:10] = both(sector-base)
                    r[10:18] = both(len(data))
                    ident = name.encode('utf-16be') if joliet else (name.upper()+';1').encode()
                    r[32] = len(ident)
                    r.extend(ident)
                    if len(r)%2:
                        r.append(0)
                    if not joliet:
                        template = records[8]
                        r.extend(template[44:template.index(b'NM')])
                        r.extend(b'NM'+bytes([5+len(name),1,0])+name.encode())
                    if len(r)%2:
                        r.append(0)
                    r[0] = len(r)
                    records.append(r)
                records[2:] = sorted(records[2:], key=lambda x:x[33:33+x[32]])
            block = b''.join(records)
            if len(block)>2048:
                raise ValueError(directory)
            iso[offset:offset+2048] = block.ljust(2048,b'\0')

