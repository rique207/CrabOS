import subprocess as sp, time
vm=sp.Popen("qemu-system-x86_64 -accel kvm -cpu host -smp 2 -m 3500 -nic none -display none -monitor stdio -cdrom CrabOS-0.2-amd64.iso".split(),stdin=sp.PIPE,stdout=sp.DEVNULL,text=True)
def cmd(s,delay=.2):
    vm.stdin.write(s+"\n")
    vm.stdin.flush()
    time.sleep(delay)
def shot(name):
    cmd("screendump /tmp/screen.ppm",1)
    sp.run(["convert","/tmp/screen.ppm",name+".jpg"],check=True)
def launch(s):
    cmd("sendkey alt-f2",2)
    for k in s: cmd("sendkey "+{" ":"spc","-":"minus"}.get(k,k)+" 35",.1)
    cmd("sendkey ret",4)
try:
    time.sleep(65)
    shot("desktop")
    launch("crabos --start")
    shot("start")
    cmd("sendkey esc",1)
    launch("crabos")
    shot("settings")
    cmd("sendkey alt-f4",1)
    launch("calamares-install-debian")
    time.sleep(8)
    shot("setup")
finally:
    vm.terminate()
    vm.wait()
