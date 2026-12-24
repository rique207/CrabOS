/* Watch the desktop window list. No polling, capture or blur pass. */
#include <X11/Xlib.h>
#include <X11/Xatom.h>
#include <stdlib.h>
#include <string.h>
#include <stdio.h>
static Display *d;
static Window root;
static Atom list, type, normal, opacity, owned, enabled, state, fullscreen;
static unsigned long *readprop(Window w, Atom key, unsigned long *size) {
    Atom actual; int format; unsigned long left;
    unsigned char *v=NULL;
    *size=0;
    if (XGetWindowProperty(d,w,key,0,4096,False,AnyPropertyType,&actual,&format,size,&left,&v)!=Success || format!=32) {
        if(v) XFree(v);
        *size=0;
        return NULL;
    }
    return (unsigned long*)v;
}
static unsigned long value(Window w, Atom key, unsigned long fallback) {
    unsigned long n,*v=readprop(w,key,&n),out=n?v[0]:fallback;
    if(v) XFree(v);
    return out;
}
static void set(Window w, Atom key, unsigned long v) {
    XChangeProperty(d,w,key,XA_CARDINAL,32,PropModeReplace,(unsigned char*)&v,1);
}
static void update(Window w,int on) {
    if(value(w,type,normal)!=normal) return;
    unsigned long n,*v=readprop(w,state,&n);
    for(unsigned long i=0;i<n;i++) if(v[i]==fullscreen) on=0;
    if(v) XFree(v);
    const unsigned long tint=0xf3333333UL;
    unsigned long current=value(w,opacity,0xffffffffUL);
    if(value(w,owned,0)) {
        if(current!=tint || !on) {
            if(current==tint) XDeleteProperty(d,w,opacity);
            XDeleteProperty(d,w,owned);
        }
    } else if(on && current==0xffffffffUL) {
        set(w,opacity,tint);
        set(w,owned,1);
    }
}
static int ignored(Display *display, XErrorEvent *e) {
    if(e->error_code!=BadWindow) fprintf(stderr,"CrabOS glass: X error %d\n", e->error_code);
    return 0;
}
int main(int argc,char **argv){
    d=XOpenDisplay(NULL);
    if(!d)return 1;
    root=DefaultRootWindow(d);
    XSetErrorHandler(ignored);
    list=XInternAtom(d,"_NET_CLIENT_LIST",False);
    type=XInternAtom(d,"_NET_WM_WINDOW_TYPE",False);
    normal=XInternAtom(d,"_NET_WM_WINDOW_TYPE_NORMAL",False);
    state=XInternAtom(d,"_NET_WM_STATE",False);
    fullscreen=XInternAtom(d,"_NET_WM_STATE_FULLSCREEN",False);
    opacity=XInternAtom(d,"_NET_WM_WINDOW_OPACITY",False);
    owned=XInternAtom(d,"_CRABOS_GLASS_WINDOW",False);
    enabled=XInternAtom(d,"_CRABOS_GLASS",False);
    int on=argc<2 || strcmp(argv[1],"off");
    set(root,enabled,on);
    if(argc>2){XCloseDisplay(d);return 0;}
    XSelectInput(d,root,PropertyChangeMask);
    for(;;){
        unsigned long n,*windows=readprop(root,list,&n);
        on=value(root,enabled,on);
        for(unsigned long i=0;i<n;i++){
            XSelectInput(d,windows[i],PropertyChangeMask);
            update(windows[i],on);
        }
        if(windows) XFree(windows);
        for(;;) {
            XEvent e; XNextEvent(d,&e);
            if(e.type!=PropertyNotify) continue;
            if(e.xproperty.window==root && (e.xproperty.atom==list || e.xproperty.atom==enabled)) break;
            if(e.xproperty.atom==state) update(e.xproperty.window,on);
        }
    }
}
