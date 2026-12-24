#!/usr/bin/python3
import gi
import subprocess
gi.require_version("Gtk","3.0")
from gi.repository import Gtk, Gio, Gdk, GdkPixbuf

ui = Gio.Settings.new("org.gnome.desktop.interface")
bg = Gio.Settings.new("org.gnome.desktop.background")
win = Gtk.Window(title="Crab Settings")
win.set_default_size(760,490)
win.set_position(Gtk.WindowPosition.CENTER)
win.set_visual(win.get_screen().get_rgba_visual() or win.get_screen().get_system_visual())
win.connect("destroy", Gtk.main_quit)
bar = Gtk.HeaderBar(title="Settings", show_close_button=True)
win.set_titlebar(bar)
css = Gtk.CssProvider()
css.load_from_data(b"""
window.background, headerbar {background:rgba(42,43,47,0.94);color:#fff;}
headerbar {border-bottom:1px solid rgba(255,255,255,0.08);box-shadow:none;}
button {background:transparent;color:#fafafa;border:none;box-shadow:none;text-shadow:none;border-radius:9px;padding:8px;}
button:hover {background:rgba(255,255,255,0.10);}
button.suggested-action, switch:checked {background:#ce5711;color:white;}
#card {background:rgba(18,19,23,0.55);border-radius:11px;padding:10px 15px;}
#nav image {color:#ff994c;}
#nav {padding:12px;border-right:1px solid rgba(255,255,255,0.09);}
#nav button {padding:10px;}
headerbar button.close, headerbar button.minimize, headerbar button.maximize {padding:0;min-width:16px;min-height:16px;border-radius:50%;color:transparent;}
headerbar button.close {background:#fa6963;}
headerbar button.minimize {background:#ffbf48;}
headerbar button.maximize {background:#55c465;}
headerbar button:hover {color:#202124;}
""")
Gtk.StyleContext.add_provider_for_screen(win.get_screen(),css,800)
root=Gtk.Box()
win.add(root)
def column():
    return Gtk.Box(orientation=Gtk.Orientation.VERTICAL,spacing=6)
nav=column()
nav.set_name("nav")
root.pack_start(nav,False,False,0)
body=column()
body.set_border_width(20)
root.pack_start(body,True,True,0)
search=Gtk.SearchEntry(placeholder_text="Search settings")
nav.add(search)
entries=[]
def launch(_,args):
    subprocess.Popen(args)
for name,icon,panel in [
    ("Personalization","preferences-desktop-wallpaper",None),
    ("System","computer","system"),("Displays","video-display","display"),
    ("Network","network-wireless","network"),("Sound","audio-volume-high","sound"),
    ("Keyboard","input-keyboard","keyboard"),("Applications","view-grid","applications"),
    ("Software updates","software-update-available","updates"),
    ("All settings","preferences-system","")]:
    b=Gtk.Button()
    box=Gtk.Box(spacing=10)
    box.add(Gtk.Image.new_from_icon_name(icon+"-symbolic",Gtk.IconSize.BUTTON))
    box.add(Gtk.Label(label=name))
    b.add(box)
    nav.add(b)
    if panel is None:
        b.get_style_context().add_class("suggested-action")
        b.connect("clicked",lambda _:search.set_text(""))
    else:
        b.connect("clicked",launch,["gnome-software","--mode=updates"] if panel=="updates" else ["gnome-control-center"]+([panel] if panel else []))
    entries.append((name,b))
search.connect("search-changed",lambda s:[b.set_visible(s.get_text().casefold() in n.casefold()) for n,b in entries])
def row(title,control):
    card=Gtk.Box(spacing=8)
    card.set_name("card")
    card.add(Gtk.Label(label=title))
    card.pack_end(control,False,False,0)
    body.add(card)
def combo(key,choices):
    c=Gtk.ComboBoxText()
    for val,label in choices: c.append(val,label)
    c.set_active_id(ui.get_string(key))
    c.connect("changed",lambda widget:ui.set_string(key,widget.get_active_id()))
    return c
row("Appearance",combo("color-scheme",[("prefer-dark","Dark"),("default","Light")]))
row("Accent color",combo("accent-color",[(v,v.title()) for v in ("orange","blue","teal","green","yellow","red","pink","purple","slate")]))
def setwall(_,filename):
    for key in ("picture-uri","picture-uri-dark"):
        bg.set_string(key,"file:///usr/share/crabos/"+filename)
wall=Gtk.Box(spacing=3)
for f in ("cycle.xml","Cove.jpg","Ember.jpg","Halo.jpg","Night.png"):
    b=Gtk.Button()
    if f.endswith("xml"): b.set_label("Auto")
    else: b.add(Gtk.Image.new_from_pixbuf(GdkPixbuf.Pixbuf.new_from_file_at_scale("/usr/share/crabos/"+f,54,34,False)))
    b.set_tooltip_text("Follow local time" if f.endswith("xml") else f.split(".")[0])
    b.connect("clicked",setwall,f)
    wall.add(b)
row("Wallpaper",wall)
row("Pointer",combo("cursor-theme",[("CrabArrow","Arrow"),("CrabDot","Dot"),("Adwaita","Classic")]))
for title,key in [("Shake to find pointer","locate-pointer"),("Animations","enable-animations")]:
    toggle=Gtk.Switch()
    ui.bind(key,toggle,"active",Gio.SettingsBindFlags.DEFAULT)
    row(title,toggle)
win.show_all()
if "--check" not in __import__("sys").argv:
    Gtk.main()
