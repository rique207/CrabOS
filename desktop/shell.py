#!/usr/bin/python3
"""CrabOS desktop launcher and preferences. Run as the signed-in user."""
import os, sys, subprocess as sp
from pathlib import Path
import gi
gi.require_version("Gtk","3.0")
from gi.repository import Gtk, Gdk, GdkPixbuf, Gio, GLib
ROOT = Path("/usr/share/crabos")
live = Path("/run/live/medium/live/filesystem.squashfs").exists()
menu = "--start" in sys.argv
window = Gtk.Window(title="Start" if menu else "CrabOS Settings")
window.set_icon_from_file(str(ROOT / ("grid.png" if menu else "settings.png")))
window.connect("destroy", Gtk.main_quit)
window.connect("key-press-event", lambda w,e: w.destroy() if e.keyval==Gdk.KEY_Escape else False)
window.set_position(Gtk.WindowPosition.CENTER)
window.set_resizable(False)
window.set_name("shell")
provider=Gtk.CssProvider()
provider.load_from_path(str(ROOT/"shell.css"))
Gtk.StyleContext.add_provider_for_screen(Gdk.Screen.get_default(),provider,800)
def box(vertical=False, space=8):
    return Gtk.Box(orientation=Gtk.Orientation.VERTICAL if vertical else Gtk.Orientation.HORIZONTAL,spacing=space)
def put(parent,child,expand=False):
    parent.pack_start(child,expand,expand,0)
    return child
def label(text,style="body"):
    w=Gtk.Label(label=text,xalign=0)
    w.set_name(style)
    return w
def image(name,size=32):
    return Gtk.Image.new_from_pixbuf(GdkPixbuf.Pixbuf.new_from_file_at_scale(str(ROOT/(name+".png")),size,size,True))
def button(content,action,style="row"):
    b=Gtk.Button()
    b.set_name(style)
    b.add(content)
    b.connect("clicked",lambda *_:action())
    return b
def error(msg):
    d=Gtk.MessageDialog(transient_for=window,modal=True,message_type=Gtk.MessageType.ERROR,buttons=Gtk.ButtonsType.CLOSE,text="Could not complete this action")
    d.format_secondary_text(str(msg)[:350])
    d.run()
    d.destroy()
def run(cmd,check=False):
    try:
        proc=sp.Popen(cmd.split(),stderr=sp.DEVNULL if check else None)
        if menu: window.hide()
        if check:
            def done():
                if proc.poll() is None: return True
                status.set_text("Changes applied" if proc.returncode==0 else "Unavailable or cancelled")
                return False
            GLib.timeout_add(300,done)
        elif menu: window.destroy()
    except OSError as e: error(e)
def item(icon,title,cmd,style="row",check=False):
    row=box(False,12)
    put(row,image(icon,26))
    put(row,label(title),True)
    return button(row,lambda:run(cmd,check),style)
def wallpaper(name):
    config=Path.home()/".config/crabos-wall"
    config.write_text(name)
    run("crabos-start",True)
def setbar(mode):
    run("crabos-layout "+mode,True)
def display_menu():
    window.set_decorated(False)
    window.set_skip_taskbar_hint(True)
    window.set_keep_above(True)
    area=Gdk.Display.get_default().get_monitor_at_point(*Gdk.Display.get_default().get_default_seat().get_pointer().get_position()[1:]).get_workarea()
    window.connect("map",lambda w: w.move(area.x+(area.width-w.get_size().width)//2,area.y+max(0,area.height-w.get_size().height-10)))
    window.connect("focus-out-event",lambda w,*_:w.destroy())
    main=box(True,14)
    main.set_border_width(22)
    window.add(main)
    search=put(main,Gtk.SearchEntry())
    search.set_placeholder_text("Search installed apps")
    title=put(main,box())
    heading=put(title,label("Pinned","section"),True)
    put(title,button(label("All apps   ›"),lambda:run("xfce4-appfinder"),"small"))
    grid=put(main,Gtk.Grid(column_spacing=3,row_spacing=4,column_homogeneous=True))
    pins=[("files","Files","thunar"),("web","Browser","firefox-esr"),("notes","Notes","mousepad"),("settings","Settings","crabos"),("store","Software","synaptic-pkexec"),("screen","Display","xfce4-display-settings"),("photo","Wallpapers","crabos --wall"),("power","Battery","xfce4-power-manager-settings"),("terminal","Terminal","xfce4-terminal"),("trash","Trash","thunar trash:///")]
    if live: pins[8]=("install","Install","crabos-install")
    def launch(app):
        try: app.launch([],None)
        except GLib.Error as e: error(e)
        else: window.destroy()
    apps=[]
    def render(*_):
        for w in grid.get_children(): grid.remove(w)
        q=search.get_text().strip().casefold()
        heading.set_text("Results" if q else "Pinned")
        if q and not apps:
            apps.extend(sorted([a for a in Gio.AppInfo.get_all() if a.should_show()],key=lambda a:a.get_display_name().casefold()))
        choices=[(a.get_icon(),a.get_display_name(),a) for a in apps if q in a.get_display_name().casefold()][:10] if q else pins
        for n,(icon,name,cmd) in enumerate(choices):
            col=box(True,6)
            if isinstance(cmd,str): pic=image(icon,39)
            else:
                pic=Gtk.Image.new_from_gicon(icon or Gio.ThemedIcon.new("application-x-executable"),Gtk.IconSize.DIALOG)
                pic.set_pixel_size(39)
            put(col,pic)
            text=put(col,label(name,"caption"))
            text.set_xalign(.5)
            text.set_max_width_chars(10)
            text.set_ellipsize(3)
            b=button(col,lambda c=cmd:run(c) if isinstance(c,str) else launch(c),"tile")
            if len(name)>10: b.set_tooltip_text(name)
            grid.attach(b,n%5,n//5,1,1)
        if not choices: grid.attach(label("No matching apps"),0,0,5,1)
        grid.show_all()
    search.connect("search-changed",render)
    search.connect("activate",lambda *_:grid.get_child_at(0,0).activate())
    grid.set_size_request(490,176)
    render()
    put(main,Gtk.Separator())
    foot=put(main,box())
    put(foot,label("CrabOS   /   Live session" if live else GLib.get_real_name(),"muted"),True)
    put(foot,item("off","Power","xfce4-session-logout","small"))
def preferences():
    root=box(False,0)
    window.add(root)
    rail=put(root,box(True,6))
    rail.set_name("rail")
    rail.set_border_width(15)
    put(rail,label("Settings","title"))
    stack=put(root,Gtk.Stack(transition_type=Gtk.StackTransitionType.CROSSFADE,transition_duration=120),True)
    stack.set_size_request(472,410)
    def page(icon,name,desc):
        content=box(True,9)
        content.set_border_width(22)
        put(content,label(name,"title"))
        put(content,label(desc,"muted"))
        stack.add_named(content,name)
        nav=box(False,10)
        put(nav,image(icon,22))
        put(nav,label(name),True)
        put(rail,button(nav,lambda:stack.set_visible_child_name(name),"nav"))
        return content
    home=page("screen","Overview","CrabOS   /   Debian 13   /   64-bit")
    put(home,Gtk.Image.new_from_file(str(ROOT/"banner.jpg")))
    if live:
        put(home,item("install","Install CrabOS…","crabos-install","primary"))
        put(home,label("Choose your language in the installer. Back up files first.","muted"))
    put(home,item("settings","All system settings","xfce4-settings-manager"))
    design=page("photo","Personalize","Choose a wallpaper")
    row=put(design,box())
    for name in ["Ember","Cove"]:
        col=box(True)
        put(col,Gtk.Image.new_from_file(str(ROOT/(name+"-small.jpg"))))
        put(col,label(name))
        put(row,button(col,lambda n=name:wallpaper(n),"tile"),True)
    put(design,label("Taskbar","section"))
    bar=put(design,box())
    for key,name in [("bar","Full width"),("dock","Compact dock")]:
        put(bar,button(label(name),lambda k=key:setbar(k)),True)
    put(design,item("screen","Display and scaling","xfce4-display-settings"))
    energy=page("power","Power","Available profiles depend on your hardware.")
    for name,profile in [("Balanced","balanced"),("Energy saver","power-saver"),("Performance","performance")]:
        put(energy,item("power",name,"powerprofilesctl set "+profile,check=True))
    put(energy,item("settings","Sleep and battery","xfce4-power-manager-settings"))
    apps=page("store","Applications","Manage software and connections")
    for args in [("store","Software packages","synaptic-pkexec"),("web","Network connections","nm-connection-editor"),("web","Bluetooth devices","blueman-manager"),("screen","Windows app preferences","winecfg"),("grid","All applications","xfce4-appfinder")]:
        put(apps,item(*args))
    updates=page("update","Updates","Automatic security updates never restart the PC.")
    for name,key in [("Enable automatic updates","on"),("Disable automatic updates","off")]:
        put(updates,item("update",name,"pkexec /usr/local/sbin/crabos-update "+key,check=True))
    put(updates,item("store","Manage updates manually","synaptic-pkexec"))
    put(rail,box(),True)
    put(rail,status)
    window.show_all()
    stack.set_visible_child_name("Personalize" if "--wall" in sys.argv else "Overview")
status=label("","muted")
if menu: display_menu()
else: preferences()
window.show_all()
Gtk.main()
