from pathlib import Path
import xml.etree.ElementTree as ET
import sys
root=Path(sys.argv[1])
config=root/"etc/skel/.config/xfce4"
channels=config/"xfconf/xfce-perchannel-xml"
channels.mkdir(exist_ok=True,parents=True)
def prop(node,key,val=None,kind=None):
    if kind is None:
        kind={int:"int",str:"string",bool:"bool",list:"array",type(None):"empty"}[type(val)]
    el=ET.SubElement(node,"property",name=key,type=kind)
    if isinstance(val,list):
        for v in val: ET.SubElement(el,"value",type="int" if isinstance(v,int) else "string",value=str(v))
    elif val is not None: el.set("value",str(val).lower() if isinstance(val,bool) else str(val))
    return el
def channel(name): return ET.Element("channel",name=name,version="1.0")
def save(node):
    ET.indent(node)
    ET.ElementTree(node).write(channels/(node.get("name")+".xml"),encoding="utf-8",xml_declaration=True)
panel=channel("xfce4-panel")
prop(panel,"configver",2)
bar=prop(prop(panel,"panels",[1]),"panel-1")
for k,v in {"position":"p=10;x=640;y=1020","position-locked":True,"length":100.0,"size":50,"icon-size":32,"plugin-ids":[14]+list(range(1,14))}.items():
    prop(bar,k,v,"double" if k=="length" else None)
plugins=prop(panel,"plugins")
def plugin(n,kind,**opts):
    node=prop(plugins,"plugin-"+str(n),kind)
    for k,v in opts.items():prop(node,k.replace("_","-"),v)
plugin(14,"clock",mode=2,digital_layout=3,digital_time_format="%a, %b %d",digital_date_format="%a, %b %d")
plugin(1,"separator",expand=True,style=0)
for i,(icon,name,cmd) in enumerate([("grid","Start","crabos --start"),("search","Search","xfce4-appfinder"),("files","Files","thunar"),("web","Browser","firefox-esr"),("store","Software","synaptic-pkexec"),("settings","Settings","crabos"),("notes","Notes","mousepad")],2):
    target=config/"panel"/("launcher-"+str(i))
    target.mkdir(exist_ok=True,parents=True)
    file=target/(str(10000000000+i)+".desktop")
    file.write_text(f"[Desktop Entry]\nType=Application\nName={name}\nExec={cmd}\nIcon=/usr/share/crabos/{icon}.png\nTerminal=false\n")
    file.chmod(0o755)
    plugin(i,"launcher",items=[file.name])
plugin(9,"tasklist",show_labels=False,grouping=1,flat_buttons=True)
plugin(10,"separator",expand=True,style=0)
plugin(11,"systray",icon_size=18,square_icons=True)
plugin(12,"pulseaudio")
plugin(13,"clock",mode=2,digital_layout=3,digital_time_format="%H:%M",digital_date_format="%b %d")
save(panel)
for name,section,settings in [
 ("xsettings","Net",{"ThemeName":"Arc-Dark","IconThemeName":"Papirus-Dark"}),
 ("xfwm4","general",{"theme":"Arc-Dark","title_font":"Cantarell Bold 10","use_compositing":True,"workspace_count":1,"button_layout":"|HMC"}),
 ("xfce4-desktop","desktop-icons",{"style":0})]:
    ch=channel(name)
    sec=prop(ch,section)
    for k,v in settings.items():prop(sec,k,v)
    if name=="xsettings":
        prop(prop(ch,"Gtk"),"FontName","Cantarell 10")
        mouse=ch.find("./property[@name='Gtk']")
        prop(mouse,"CursorThemeName","CrabArrow")
        prop(mouse,"CursorThemeSize",32)
        pointer=prop(ch,"Mouse")
        prop(pointer,"CursorThemeName","CrabArrow")
        prop(pointer,"CursorThemeSize",32)
    save(ch)
