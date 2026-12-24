import json, socket
import subprocess as sp, time
sp.run("qemu-img create -f qcow2 /tmp/empty.qcow2 40G".split(),check=True)
vm=sp.Popen("qemu-system-x86_64 -accel kvm -cpu host -smp 2 -m 3500 -drive file=/tmp/empty.qcow2,if=virtio,format=qcow2 -boot once=d -usb -device usb-tablet -nic none -display none -qmp unix:/tmp/crab-qmp,server=on,wait=off -monitor stdio -cdrom CrabOS-0.2-amd64.iso".split(),stdin=sp.PIPE,stdout=sp.DEVNULL,text=True)
def cmd(s,delay=.2):
    vm.stdin.write(s+"\n")
    vm.stdin.flush()
    time.sleep(delay)
def pointer(x,y):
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
        for down in (True,False):
            execute('input-send-event',events=[{"type":"btn","data":{"button":"left","down":down}}])
            time.sleep(.12)

def shot(name):
    cmd("screendump /tmp/screen.ppm",1)
    sp.run(["convert","/tmp/screen.ppm",name+".jpg"],check=True)
def launch(s):
    cmd("sendkey alt-f2",2)
    for k in s: cmd("sendkey "+{"C":"shift-c"," ":"spc","-":"minus"}.get(k,k)+" 35",.1)
    time.sleep(.8)
    cmd("sendkey ret",4)
try:
    time.sleep(44)
    shot("desktop")
    launch("crabos --start")
    shot("start")
    cmd("sendkey esc",1)
    launch("crabos")
    shot("settings")
    cmd("sendkey alt-f4",1)
    launch("crabos-start Cove")
    launch("crabos --wall")
    shot("personalize")
    cmd("sendkey alt-f4",1)
    launch("crabos --pointer")
    shot("pointer")
    cmd("sendkey alt-f4",1)
    launch("crabos-install")
    time.sleep(10)
    shot("setup")
    for step in ["location","keyboard","partitions"]:
        pointer(25900,27670)
        time.sleep(2)
        shot(step)
finally:
    vm.terminate()
    vm.wait()
