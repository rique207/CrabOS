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
    screen=window.get_screen()
    visual=screen.get_rgba_visual()
    if visual and screen.is_composited(): window.set_visual(visual)
    area=Gdk.Display.get_default().get_monitor_at_point(*Gdk.Display.get_default().get_default_seat().get_pointer().get_position()[1:]).get_workarea()
    window.connect("map",lambda w: w.move(area.x+(area.width-w.get_size().width)//2,area.y+max(0,area.height-w.get_size().height-10)))
    window.connect("focus-out-event",lambda w,*_:w.destroy())
    window.get_style_context().add_class("start")
    conf=Path.home()/".config"
    if not (conf/"crabos-opaque").exists():
        wall=(conf/"crabos-wall").read_text().strip() if (conf/"crabos-wall").exists() else "Halo"
        if wall in ("Ember","Cove","Halo"):
            window.get_style_context().add_class(wall)
    main=box(True,12)
    main.set_border_width(18)
    window.add(main)
    search=put(main,Gtk.SearchEntry())
    search.set_placeholder_text("Search apps")
    panes=put(main,box(False,14))
    left=put(panes,box(True,1))
    left.set_size_request(246,318)
    put(panes,Gtk.Separator(orientation=Gtk.Orientation.VERTICAL))
    right=put(panes,box(True,3))
    right.set_size_request(212,-1)
    pins=[("files","Files","thunar"),("web","Browser","firefox-esr"),("notes","Notes","mousepad"),("store","Software","synaptic-pkexec"),("settings","Settings","crabos"),("photo","Personalize","crabos --wall"),("install","Install CrabOS","crabos-install") if live else ("terminal","Terminal","xfce4-terminal")]
    apps=[]
    shortcuts={
      "Files":[("Home folder","thunar"),("Trash","thunar trash:///")],
      "Browser":[("New window","firefox-esr --new-window about:blank"),("Private window","firefox-esr --private-window")],
      "Notes":[("New document","mousepad --disable-server")],
      "Software":[("Manage packages","synaptic-pkexec"),("Windows apps","winecfg")],
      "Settings":[("Display","xfce4-display-settings"),("Bluetooth","blueman-manager"),("Connections","nm-connection-editor"),("Power","xfce4-power-manager-settings")],
      "Personalize":[("Wallpaper","crabos --wall"),("Appearance","xfce4-appearance-settings")],
      "Install CrabOS":[("Open installer","crabos-install")],
      "Terminal":[("New window","xfce4-terminal")]}
    def tasks(name):
        for w in right.get_children(): w.destroy()
        put(right,label(name,"section"))
        for title,cmd in shortcuts[name]:
            put(right,button(label(title),lambda *_args,c=cmd:run(c),"action"))
        if name=="Install CrabOS":
            note=put(right,label("Select your language on the first screen. Back up files before installing.","muted"))
            note.set_line_wrap(True)
            note.set_max_width_chars(23)
        right.show_all()
    def launch(app):
        try: app.launch([],None)
        except GLib.Error as e: error(e)
        else: window.destroy()
    def render(*_):
        for w in left.get_children(): w.destroy()
        q=search.get_text().strip().casefold()
        if q and not apps:
            apps.extend(sorted([a for a in Gio.AppInfo.get_all() if a.should_show()],key=lambda a:a.get_display_name().casefold()))
        choices=[(a.get_icon(),a.get_display_name(),a) for a in apps if q in a.get_display_name().casefold()][:7] if q else pins
        for icon,name,cmd in choices:
            row=box(False,12)
            if isinstance(cmd,str): pic=image(icon,32)
            else:
                pic=Gtk.Image.new_from_gicon(icon or Gio.ThemedIcon.new("application-x-executable"),Gtk.IconSize.DND)
                pic.set_pixel_size(32)
            put(row,pic)
            text=put(row,label(name),True)
            text.set_max_width_chars(18)
            text.set_ellipsize(3)
            b=put(left,button(row,lambda c=cmd:run(c) if isinstance(c,str) else launch(c),"pin"))
            if not q:
                put(row,label("›","arrow"))
                b.connect("enter-notify-event",lambda *_,n=name:tasks(n))
                b.connect("focus-in-event",lambda *_,n=name:tasks(n))
        if not choices: put(left,label("No matching apps","muted"))
        left.show_all()
        tasks("Settings")
    search.connect("search-changed",render)
    search.connect("activate",lambda *_:left.get_children()[0].activate())
    render()
    put(main,Gtk.Separator())
    foot=put(main,box())
    put(foot,item("grid","All apps","xfce4-appfinder","small"))
    put(foot,box(),True)
    put(foot,item("off","Power","xfce4-session-logout","small"))

def preferences():
    titlebar=Gtk.HeaderBar()
    titlebar.set_name("crabbar")
    titlebar.set_show_close_button(False)
    titlebar.set_custom_title(label("CrabOS   /   Settings","caption"))
    titlebar.pack_start(image("grid",22))
    controls=box(False,2)
    for symbol,action,tip in [("−",window.iconify,"Minimize"),("×",window.destroy,"Close")]:
        b=put(controls,button(Gtk.Label(label=symbol),action,"close" if tip=="Close" else "minimize"))
        b.set_tooltip_text(tip)
    titlebar.pack_end(controls)
    window.set_titlebar(titlebar)
    root=box(False,0)
    window.add(root)
    rail=put(root,box(True,6))
    rail.set_name("rail")
    rail.set_border_width(15)
    put(rail,label("Workspace","section"))
    stack=put(root,Gtk.Stack(transition_type=Gtk.StackTransitionType.CROSSFADE,transition_duration=120),True)
    stack.set_size_request(472,410)
    pages={}
    def select(name):
        stack.set_visible_child_name(name)
        for key,b in pages.items():
            context=b.get_style_context()
            if key==name: context.add_class("active")
            else: context.remove_class("active")
    def page(icon,name,desc):
        content=box(True,9)
        content.set_border_width(22)
        put(content,label(name,"title"))
        put(content,label(desc,"muted"))
        stack.add_named(content,name)
        nav=box(False,10)
        put(nav,image(icon,22))
        put(nav,label(name),True)
        pages[name]=put(rail,button(nav,lambda:select(name),"nav"))
        return content
    home=page("screen","Overview","CrabOS   /   Debian 13   /   64-bit")
    put(home,Gtk.Image.new_from_file(str(ROOT/"banner.jpg")))
    if live:
        put(home,item("install","Install CrabOS…","crabos-install","primary"))
        put(home,label("Choose your language in the installer. Back up files first.","muted"))
    put(home,item("settings","All system settings","xfce4-settings-manager"))
    design=page("photo","Personalize","Choose a wallpaper")
    row=put(design,box())
    for name in ["Halo","Ember","Cove"]:
        col=box(True)
        put(col,Gtk.Image.new_from_file(str(ROOT/(name+"-small.jpg"))))
        put(col,label(name))
        put(row,button(col,lambda n=name:wallpaper(n),"tile"),True)
    put(design,label("Taskbar","section"))
    bar=put(design,box())
    for key,name in [("bar","Full width"),("dock","Compact dock")]:
        put(bar,button(label(name),lambda k=key:setbar(k)),True)
    effects=put(design,box())
    put(effects,label("Transparency"),True)
    toggle=put(effects,Gtk.Switch())
    toggle.set_active(not (Path.home()/".config/crabos-opaque").exists())
    toggle.connect("notify::active",lambda sw,*_:run("crabos-effects "+("on" if sw.get_active() else "off"),True))
    put(design,item("CrabArrow","Pointer style and shake","crabos --pointer"))
    cursor=page("CrabArrow","Pointer","Choose a pointer style")
    pref=Path.home()/".config/crabos-pointer"
    values=pref.read_text().split() if pref.exists() else ["0","1"]
    selected=values[0:1]==["1"]
    grow=Gtk.Switch()
    grow.set_active(values[1:2]!=["0"])
    options=put(cursor,box())
    choices={}
    def highlight():
        for key,b in choices.items():
            b.set_name("picked" if key==selected else "row")
    def change(dot):
        nonlocal selected
        selected=dot
        theme="CrabDot" if dot else "CrabArrow"
        pref.write_text(f"{int(dot)} {int(grow.get_active())}")
        default=Path.home()/".icons/default/index.theme"
        if default.exists() and "Inherits=Crab" in default.read_text():
            default.write_text("[Icon Theme]\nInherits="+theme+"\n")
        for channel in ("Gtk","Mouse"):
            sp.run(["xfconf-query","-c","xsettings","-p","/"+channel+"/CursorThemeName","-s",theme])
        run("crabos-pointer refresh")
        highlight()
    for dot,style,name in [(False,"CrabArrow","Rounded arrow"),(True,"CrabDot","Dot")]:
        col=box(True,10)
        put(col,image(style,48))
        title=put(col,label(name))
        title.set_xalign(.5)
        choices[dot]=put(options,button(col,lambda d=dot:change(d)),True)
    highlight()
    row=put(cursor,box())
    put(row,label("Shake to find pointer"),True)
    put(row,grow)
    grow.connect("notify::active",lambda *_:change(selected))
    put(cursor,label("Move quickly back and forth to enlarge the pointer.","muted"))
    put(cursor,label("Some apps use their own cursor or need reopening.","muted"))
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
    select("Pointer" if "--pointer" in sys.argv else "Personalize" if "--wall" in sys.argv else "Overview")
status=label("","muted")
if menu: display_menu()
else: preferences()
window.show_all()
Gtk.main()
