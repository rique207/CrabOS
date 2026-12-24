from pathlib import Path as P
import shutil,re,xml.etree.ElementTree as ET
def write(p,t):
 p=P(p);p.parent.mkdir(parents=True,exist_ok=True);p.write_text(t)
def replace(p,items):
 t=P(p).read_text()
 for k,v in items:t=t.replace(k,v)
 write(p,t)
root=P('etc/skel/.config/xfce4/xfconf/xfce-perchannel-xml')
s=P('etc/xdg/xfce4/xfconf/xfce-perchannel-xml/xsettings.xml').read_text().replace('value="Xfce"','value="Arc-Dark"').replace('value="Tango"','value="Papirus-Dark"').replace('value="Sans 10"','value="Noto Sans 10"')
write(root/'xsettings.xml',s)
write(root/'xfwm4.xml','''<channel name="xfwm4" version="1.0"><property name="general" type="empty">
<property name="theme" type="string" value="Arc-Dark"/>
<property name="title_font" type="string" value="Noto Sans Bold 10"/>
<property name="use_compositing" type="bool" value="true"/>
<property name="show_frame_shadow" type="bool" value="true"/>
<property name="button_layout" type="string" value="O|HMC"/>
</property></channel>''')
tree=ET.parse('etc/xdg/xfce4/panel/default.xml')
pan=tree.find("property[@name='panels']")
pan.remove(pan.findall('value')[1]);pan.remove(pan.find("property[@name='panel-2']"))
p=pan.find("property[@name='panel-1']")
for key,v in [('position','p=10;x=0;y=0'),('size','46'),('icon-size','26')]:p.find("property[@name='%s']"%key).set('value',v)
plugins=tree.find("property[@name='plugins']")
ids=p.find("property[@name='plugin-ids']")
for item in list(ids):ids.remove(item)
for i in [1,13,14,15,2,3,6,7,8,10]:ET.SubElement(ids,'value',type='int',value=str(i))
for item in list(plugins):
 i=int(item.get('name')[7:])
 if i not in (1,13,14,15,2,3,6,7,8,10):plugins.remove(item)
 elif i==1:item.set('value','whiskermenu')
 elif i==2:ET.SubElement(item,'property',name='show-labels',type='bool',value='false')
 elif i==7:item.set('value','pulseaudio');item.remove(item[0])
 elif i in [13,14,15]:item[0][0].set('value',{13:'crabos.desktop',14:'thunar.desktop',15:'firefox-esr.desktop'}[i])
tree.write(root/'xfce4-panel.xml')
write('etc/skel/.config/xfce4/panel/whiskermenu-1.rc','button-icon=/usr/share/crabos/crabos.png\nshow-button-title=false\nshow-button-icon=true\nfavorites=crabos.desktop,thunar.desktop,firefox-esr.desktop,mousepad.desktop,xfce4-terminal.desktop\n')
for icon in P('usr/share/icons/Papirus').glob('*/places/folder*.svg'):
 if icon.is_symlink() and 'blue' in str(icon.readlink()):
  new=str(icon.readlink()).replace('blue','orange')
  if (icon.parent/new).exists():icon.unlink();icon.symlink_to(new)
for f in ['usr/share/backgrounds/xfce/xfce-blue.jpg','usr/share/images/desktop-base/desktop-background']:
 p=P(f);p.unlink(missing_ok=True);p.parent.mkdir(parents=True,exist_ok=True);p.symlink_to('/usr/share/crabos/ember.jpg')
cal=P('etc/calamares')
brand=cal/'branding/debian'
replace(brand/'branding.desc',[('Debian GNU/Linux','CrabOS'),('Debian 13','CrabOS 0.1'),('Debian','CrabOS'),(' 13\n',' "0.1"\n'),('#26475b','#272425'),('#265370','#AD430F'),('800px,580px','870px,590px')])
for image in ['debian-logo.png','welcome.png','slide1.png']:shutil.copyfile('usr/share/crabos/crabos.png',brand/image)
replace(brand/'show.qml',[('467; height: 280','180; height: 160'),('Welcome to Debian GNU/Linux.','A instalar o CrabOS'),('The rest of the installation is automated and should complete in a few minutes.','Mantém o computador ligado até a instalação terminar.'),('width: 600','width: 400')])
p=cal/'settings.conf'
write(p,re.sub('(?m)^  - (sources-.*|bootloader-config|dpkg-unsafe-io.*|packages)\n','',p.read_text()).replace('prompt-install: false','prompt-install: true').replace('  - umount','  - shellprocess\n  - umount'))
write(cal/'modules/shellprocess.conf','''---
dontChroot: false
timeout: 600
script:
  - "rm -f /etc/xdg/autostart/calamares-desktop-icon.desktop /usr/share/applications/calamares-install-debian.desktop /usr/share/applications/calamares.desktop"
  - "systemctl disable live-config.service"
  - "update-grub"
''')
replace(cal/'modules/users.conf',[('minLength: -1','minLength: 8'),('minlen=0','minlen=8')])
replace(cal/'modules/finished.conf',[('restartNowChecked: true','restartNowChecked: false')])
replace('usr/share/applications/calamares-install-debian.desktop',[('Install Debian','Instalar CrabOS'),('Icon=install-debian','Icon=/usr/share/crabos/crabos.png'),('Debian Live','CrabOS')])
write('etc/os-release' if not P('etc/os-release').is_symlink() else 'usr/lib/os-release','''PRETTY_NAME="CrabOS 0.1 (Debian 13)"
NAME="CrabOS"
VERSION="0.1"
VERSION_ID="13"
VERSION_CODENAME=trixie
ID=debian
ID_LIKE=debian
''')
write('etc/issue','CrabOS 0.1  •  Debian 13\\n')
write('etc/resolv.conf','')
write('etc/NetworkManager/conf.d/10-crabos.conf','[main]\ndns=default\nrc-manager=file\n')
write('etc/apt/apt.conf.d/52crabos-security','''#clear Unattended-Upgrade::Origins-Pattern;
Unattended-Upgrade::Origins-Pattern { "origin=Debian,codename=trixie-security,label=Debian-Security"; };
''')
