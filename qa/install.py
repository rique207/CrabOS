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
args="qemu-system-x86_64 -accel kvm -cpu host -smp 2 -m 4096 -nic none -display none -qmp unix:/tmp/crab-qmp,server=on,wait=off -monitor stdio -usb -device usb-tablet".split()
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
    extra=['-boot','once=d','-cdrom','CrabOS-1.1-amd64.iso'] if live else []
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
    for c in text: key({'-':'minus',' ':'spc'}.get(c,c))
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
    time.sleep(50)
    for i in range(24):
        screen=shot('ready'+str(i))
        if any(t.lower() in ('calendar','memory','system') for t,_,_ in screen):
            time.sleep(10)
            verify=shot('desktop')
            if any(t.lower() in ('calendar','memory','system') for t,_,_ in verify):break
        time.sleep(6)
    else: raise RuntimeError("Live desktop not ready")
    pointer(16384,32767,False)
    time.sleep(1)
    shot('dock')
    pointer(16384,0,False)
    time.sleep(1)
    shot('panel')
    pointer(16400,12000,False)
    time.sleep(1)
    if mode=='bios':
        # The close controls appear only while a card is hovered.
        pointer(int((w-43)*32767/w),int(76*32767/h),False)
        time.sleep(1)
        shot('hover')
        click(w-39,76)
        shot('removed')
        for widget,value in [('calendar','false'),('system','false'),('calendar','true'),('system','true')]:
            key('alt-f2',1)
            type_text('gsettings set org.crabos.desktop '+widget+' '+value)
            key('ret',1)
            shot(widget+'-'+value)
    key('alt-f2',2)
    type_text('crab-settings')
    key('ret',6)
    settings_words=shot('settings')
    pointer(16384,32767,False)
    time.sleep(1)
    shot('coast')
    pointer(16400,12000,False)
    if mode=='bios':
        pos=find(settings_words,'desktop')
        if pos:
            click(*pos)
            shot('options')
            key('alt-f4',2)
    key('alt-f4',2)
    key('meta_l',3)
    shot('bar')
    type_text('firefox')
    time.sleep(2)
    words=shot('search')
    key('ret',12)
    shot('firefox')
    key('alt-f4',2)
    key('esc',1)
    key('alt-f2',2)
    type_text('crabos-install')
    time.sleep(1)
    key('ret',14)
    for name in ['welcome','region','keyboard']:
        words=shot(name)
        advance(words)
    words=shot('partition')
    pos=find(words,'erase')
    if not pos: raise RuntimeError('No erase option on the blank VM disk')
    click(*pos,2)
    advance(shot('chosen'))
    words=shot('account')
    if not ((find(words,'name') or find(words,'password') or find(words,'log'))): raise RuntimeError('Check user page')
    type_text('tester')
    for _ in range(3): key('tab',.35)
    pwd=secrets.token_hex(6)
    for x in (380,600):
        click(x+(w-1280)//2,362+(h-800)//2,.45)
        key('ctrl-a',.35)
        for c in pwd: key(c,.25)
    time.sleep(2)
    shot('credentials')
    click(1010+(w-1280)//2,710+(h-800)//2,2)
    pointer(2000,2000,False)
    words=shot('review')
    install=next(((x,y) for t,x,y in words if 'install' in t.lower() and x>w*.6 and y>h*.7),None)
    if not install and (w,h)==(1280,800) and any('/dev/vda' in t for t,_,_ in words):
        install=(1008,710)
    if not install: raise RuntimeError('Check summary')
    click(*install)
    pointer(2000,2000,False)
    words=shot('confirm')
    pos=find(words,'now')
    if pos: click(*pos)
    else: key('alt-i')
    pointer(2000,2000,False)
    for i in range(28):
        time.sleep(10)
        words=shot('progress'+str(i))
        if find(words,'failed') or find(words,'error'): raise RuntimeError('Check installation log')
        if find(words,'done') or find(words,'finished') or find(words,'all') and find(words,'set'): break
    else: raise RuntimeError('Installation timed out')
    cmd('system_powerdown',5)
    if vm.poll() is None: vm.terminate()
    vm.wait()
    vm=boot(False)
    time.sleep(38)
    shot('cold-boot')
    key('ret',2)
    type_text(pwd)
    key('ret',14)
    shot('login')
    key('alt-f2',2)
    type_text('crab-settings')
    key('ret',6)
    words=shot('installed-settings')
    assert find(words,'wallpaper') or find(words,'animations'), "Installed desktop unavailable"
finally:
    vm.terminate()
    vm.wait()
    tmp.cleanup()
