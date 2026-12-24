/* A short series of deliberate reversals temporarily enlarges the pointer.
 * Listen only for movement, never grab input or reposition the pointer. */
#include <X11/Xlib.h>
#include <X11/Xcursor/Xcursor.h>
#include <X11/extensions/Xfixes.h>
#include <X11/extensions/XInput2.h>
#include <time.h>
#include <poll.h>
#include <stdlib.h>
#include <stdio.h>
#include <string.h>
static Display *d;
static Window root;
static Atom prefs;
static int dot,shake;
static long now(void) {
    struct timespec t;
    clock_gettime(CLOCK_MONOTONIC,&t);
    return t.tv_sec*1000L+t.tv_nsec/1000000;
}
static void apply(int large){
    const char *names[]={"left_ptr","default","arrow","top_left_arrow",NULL};
    XcursorSetTheme(d,dot?"CrabDot":"CrabArrow");
    XcursorSetDefaultSize(d,large?80:32);
    for(int i=0;names[i];i++){
        Cursor c=XcursorLibraryLoadCursor(d,"left_ptr");
        if(!c)continue;
        XFixesSetCursorName(d,c,names[i]);
        XFixesChangeCursorByName(d,c,names[i]);
        if(i==0)XDefineCursor(d,root,c);
        XFreeCursor(d,c);
    }
    XFlush(d);
}
static void readprefs(void){
    char file[4096];
    snprintf(file,sizeof file,"%s/.config/crabos-pointer",getenv("HOME"));
    FILE *f=fopen(file,"r");
    dot=0;shake=1;
    if(f){
        if(fscanf(f,"%d %d",&dot,&shake)!=2){dot=0;shake=1;}
        fclose(f);
    }
    apply(0);
}
int main(int argc,char **argv){
    d=XOpenDisplay(NULL);
    if(!d)return 1;
    root=DefaultRootWindow(d);
    prefs=XInternAtom(d,"_CRABOS_POINTER_SETTINGS",False);
    if(argc>1){
        if(!strcmp(argv[1],"show")){
            XFixesCursorImage *im=XFixesGetCursorImage(d);
            if(!im)return 1;
            printf("%dx%d hotspot %d,%d\n",im->width,im->height,im->xhot,im->yhot);
            XFree(im);
        }else XChangeProperty(d,root,prefs,prefs,8,PropModeReplace,(unsigned char*)"1",1);
        XCloseDisplay(d); return 0;
    }
    int opcode,event,error,major=2,minor=0;
    if(!XQueryExtension(d,"XInputExtension",&opcode,&event,&error) ||
        XIQueryVersion(d,&major,&minor)!=Success || !XFixesQueryExtension(d,&event,&error))return 1;
    unsigned char mask[XIMaskLen(XI_RawMotion)]={0};
    XISetMask(mask,XI_RawMotion);
    XIEventMask input={XIAllMasterDevices,sizeof mask,mask};
    XISelectEvents(d,root,&input,1);
    XSelectInput(d,root,PropertyChangeMask);
    readprefs();
    struct pollfd fd={ConnectionNumber(d),POLLIN,0};
    long until=0,last=0;
    int px=0,py=0,dx=0,dy=0,turns=0;
    for(;;){
        long t=now();
        if(until && t>=until){apply(0);until=0;turns=0;last=0;}
        if(!XPending(d) && poll(&fd,1,until?(int)(until-t):-1)<=0)continue;
        int motion=0;
        while(XPending(d)){
            XEvent e;XNextEvent(d,&e);
            if(e.type==PropertyNotify && e.xproperty.atom==prefs){readprefs();until=0;last=0;}
            if(e.type==GenericEvent && e.xcookie.extension==opcode && e.xcookie.evtype==XI_RawMotion)
                motion=1;
        }
        if(!motion || !shake)continue;
        Window a,b;int x,y,u,v;unsigned buttons;
        if(!XQueryPointer(d,root,&a,&b,&x,&y,&u,&v,&buttons))continue;
        t=now();
        if(!last || t-last>260 || (buttons&(Button1Mask|Button2Mask|Button3Mask))){
            last=t;px=x;py=y;dx=dy=turns=0;continue;
        }
        int sx=x-px,sy=y-py;
        if(abs(sx)+abs(sy)<42)continue;
        if((long)sx*dx+(long)sy*dy<0)turns++;
        dx=sx;dy=sy;px=x;py=y;last=t;
        if(turns>=3){
            if(!until)apply(1);
            until=t+800;
            turns=0;
        }
    }
}
