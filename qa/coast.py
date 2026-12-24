import json, socket
"""Exercise Calamares with a new virtual disk. No host device passthrough."""
import subprocess as sp, time, sys, shutil, tempfile, secrets, csv, io, re
from pathlib import Path
from PIL import Image
mode=sys.argv[1]
assert mode in ('bios','uefi')
snap=Path("shots")
snap.mkdir(exist_ok=True)
tmp=tempfile.TemporaryDirectory()
disk=Path(tmp.name)/'disk.qcow2'
sp.run(["qemu-img","create","-f","qcow2",str(disk),"42G"],check=True)
args="qemu-system-x86_64 -accel kvm -cpu host -smp 2 -m 4096 -nic user,model=virtio-net-pci -vga virtio -display none -qmp unix:/tmp/crab-qmp,server=on,wait=off -monitor stdio -usb -device usb-tablet".split()
args+=["-drive",f"file={disk},format=qcow2,if=virtio"]
if mode=='bios' and '--icons' in sys.argv:
    import hashlib
    for line in (Path(__file__).resolve().parents[1]/'gnome/icons.list').read_text().splitlines():
        name,digest,url,_=line.split()
        asset=Path(tmp.name)/(name+'.png')
        sp.run(['curl','-fsS','--retry','2','--max-time','12',url,'-o',str(asset)],check=True)
        assert hashlib.sha256(asset.read_bytes()).hexdigest()==digest
        args+=['-fw_cfg',f'name=opt/coast/{name},file={asset}']
if mode=='uefi':
    vars=Path(tmp.name)/'vars.fd'
    shutil.copyfile('/usr/share/OVMF/OVMF_VARS_4M.fd',vars)
    args+=['-drive','if=pflash,format=raw,readonly=on,file=/usr/share/OVMF/OVMF_CODE_4M.fd','-drive',f'if=pflash,format=raw,file={vars}']
def boot(live):
    extra=['-boot','once=d','-cdrom','CrabOS-1.2-amd64.iso'] if live else []
    return sp.Popen(args+extra,stdin=sp.PIPE,stdout=sp.DEVNULL,text=True)
def cmd(s,delay=.16):
    vm.stdin.write(s+'\n')
    vm.stdin.flush()
    time.sleep(delay)
def pointer(x,y,press=True):
    with socket.socket(socket.AF_UNIX) as sock:
        sock.connect('/tmp/crab-qmp')
        reader=sock.makefile('rb')
        reader.readline()
        def execute(op,**kw):
            sock.sendall((json.dumps({"execute":op,"arguments":kw})+"\n").encode())
            while True:
                result=json.loads(reader.readline())
                if "error" in result: raise RuntimeError(result)
                if "return" in result: return result["return"]
        execute('qmp_capabilities')
        execute('input-send-event',events=[{"type":"abs","data":{"axis":a,"value":v}} for a,v in [('x',x),('y',y)]])
        time.sleep(.2)
        if not press: return
        for down in (True,False):
            execute('input-send-event',events=[{"type":"btn","data":{"button":"left","down":down}}])
            time.sleep(.12)

def key(k,t=.13): cmd('sendkey '+k+' 40',t)
def type_text(text):
    for c in text: key({'.':'dot','-':'minus',' ':'spc'}.get(c,c))
def shot(name):
    global w,h
    path=Path(tmp.name)/'s.ppm'
    cmd("screendump "+str(path),.5)
    im=Image.open(path)
    w,h=im.size
    im.save(snap/(name+'.jpg'),quality=90)
    tsv=sp.check_output(['tesseract',str(path),'stdout','--psm','11','tsv'],stderr=sp.DEVNULL,text=True)
    words=[(r['text'].strip(),int(r['left'])+int(r['width'])//2,int(r['top'])+int(r['height'])//2) for r in csv.DictReader(io.StringIO(tsv),delimiter='\t',quoting=csv.QUOTE_NONE) if r.get('text','').strip()]
    print(name,w,h,' '.join(x[0] for x in words)[:600],flush=True)
    return words
def find(words,word):
    return next(((x,y) for t,x,y in words if t.strip(' .:|_[]()').lower()==word and x>w*.24),None)
def click(x,y,delay=1):
    pointer(int(x*32767/w),int(y*32767/h))
    time.sleep(delay)
def advance(words):
    pos=find(words,'next')
    if pos: click(*pos,2)
    else: key('alt-n',2)
vm=boot(True)
try:
    time.sleep(47)
    for i in range(10):
        screen=shot('ready'+str(i))
        if any('calendar' in t.lower() or 'system' in t.lower() for t,_,_ in screen):break
        time.sleep(8)
    key('alt-f2',2)
    type_text('desktop')
    shot('search')
    key('ret',8)
    shot('preferences')
    pointer(16500,32767,False)
    time.sleep(5)
    shot('dock')
    key('alt-f4',1)
    key('meta_l-ret',4)
    type_text('getent hosts dl.flathub.org')
    key('ret',6)
    shot('dns')
    key('alt-f4',1)
    key('alt-f2',2)
    type_text('install crabos')
    key('ret',14)
    installer=shot('installer')
    assert any('next' in t.lower() or 'welcome' in t.lower() for t,_,_ in installer)
finally:
    vm.terminate()
    vm.wait()
