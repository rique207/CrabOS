#!/bin/bash
set -euo pipefail
root=$1
rm -f "$root/etc/xdg/autostart/com.system76.CosmicInitialSetup.desktop"
sed -i '/^  - displaymanager$/d' "$root/etc/calamares/settings.conf" 2>/dev/null || true
cfg=$root/usr/share/cosmic
sed -i 's/Screenshot: "cosmic-screenshot"/Screenshot: "avroshot"/' "$cfg/com.system76.CosmicSettings.Shortcuts/v1/system_actions"
for f in "$cfg"/com.system76.CosmicBackground*/v1/all; do
 sed -i 's|source: Path(.*),|source: Path("/usr/share/crabos/Night.png"),|' "$f"
done
for f in "$cfg"/com.system76.CosmicTheme.Dark/v*/accent*; do
 sed -i 's/63D0DF/FF862D/g;s/63BAC6/EE7420/g;s/3C737A/904317/g;s/326870/8C4B26/g' "$f"
done
for f in "$cfg"/com.system76.CosmicTheme.Dark.Builder/v*/accent; do echo 'Some("#FF862DFF")' >"$f"; done
if [ -e "$root/usr/share/applications/io.github.cosmic_utils.weather-applet.desktop" ]; then
 sed -i 's/org.crabos.Weather/io.github.cosmic_utils.weather-applet/' "$cfg/com.system76.CosmicPanel.Panel/v1/plugins_wings"
else
 sed -i 's/org.crabos.Weather/com.system76.CosmicPanelWorkspacesButton/' "$cfg/com.system76.CosmicPanel.Panel/v1/plugins_wings"
fi
