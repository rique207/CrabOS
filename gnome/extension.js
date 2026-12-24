import St from 'gi://St';
import Gio from 'gi://Gio';
import GLib from 'gi://GLib';
import Shell from 'gi://Shell';
import Clutter from 'gi://Clutter';
import {Extension} from 'resource:///org/gnome/shell/extensions/extension.js';
import * as Main from 'resource:///org/gnome/shell/ui/main.js';
import * as Favorites from 'resource:///org/gnome/shell/ui/appFavorites.js';

export default class Coast extends Extension {
    enable() {
        this.panel = Main.layoutManager.panelBox;
        Main.panel.add_style_class_name('coast-panel');
        this.brand = new St.BoxLayout({style_class:'coast-title'});
        this.brand.add_child(new St.Icon({gicon:Gio.icon_new_for_string('/usr/share/crabos/crabos.png'),icon_size:21}));
        this.brand.add_child(new St.Label({text:'Crab OS', y_align:Clutter.ActorAlign.CENTER}));
        Main.panel._leftBox.insert_child_at_index(this.brand,0);
        this.activities = Main.panel.statusArea.activities?.container;
        this.activities?.hide();
        this.dock = new St.BoxLayout({style_class:'coast-dock',reactive:true});
        Main.layoutManager.addChrome(this.dock,{affectsStruts:false,trackFullscreen:false});
        this.favorites = Favorites.getAppFavorites();
        this.changed = this.favorites.connect('changed',()=>this.populate());
        this.monitors = Main.layoutManager.connect('monitors-changed',()=>this.populate());
        this.iface = new Gio.Settings({schema_id:'org.gnome.desktop.interface'});
        this.populate();
        this.history=[];
        this.grace = GLib.get_monotonic_time()+3500000;
        this.timer = GLib.timeout_add(GLib.PRIORITY_DEFAULT,65,()=>this.tick());
        if (Main.layoutManager._startingUp)
            this.start = Main.layoutManager.connect('startup-complete',()=>Main.overview.hide());
    }
    populate() {
        this.dock.destroy_all_children();
        const apps = [...this.favorites.getFavorites()];
        const installer = Shell.AppSystem.get_default().lookup_app('crab-install.desktop');
        if (installer) apps.push(installer);
        const width = Main.layoutManager.primaryMonitor?.width ?? 1024;
        const size = Math.max(20,Math.min(48,Math.floor((width-48)/Math.max(1,apps.length))-20));
        for (const app of apps) {
            const b = new St.Button({child:app.create_icon_texture(size),accessible_name:app.get_name(),
                style_class:'coast-app',can_focus:true,track_hover:true});
            b.connect('clicked',()=>app.activate());
            const sync = ()=>b.set_style(app.get_n_windows()?'border-color:#ff934e;':null);
            const id = app.connect('windows-changed',sync);
            b.connect('destroy',()=>app.disconnect(id));
            sync();
            this.dock.add_child(b);
        }
        this.bottom = undefined;
    }
    slide(actor,visible,offset) {
        actor.ease({translation_y:visible?0:offset,duration:190,mode:Clutter.AnimationMode.EASE_OUT_CUBIC});
    }
    tick() {
        const m = Main.layoutManager.primaryMonitor;
        if (!m) return GLib.SOURCE_CONTINUE;
        const [x,y] = global.get_pointer();
        const now = GLib.get_monotonic_time();
        const inside = x>=m.x && x<m.x+m.width;
        const first = now<this.grace;
        const top = !!(!Main.overview.visible && (first || Main.panel.menuManager.activeMenu ||
            (inside && y>=m.y && y<=m.y+(this.top?this.panel.height+8:1))));
        if (top!==this.top && this.panel.height>0) {
            this.top=top;
            this.slide(this.panel,top,-this.panel.height);
        }
        const dock = this.dock;
        const edge=m.y+m.height;
        if (dock.width && dock.height) {
            const dx=Math.round(m.x+(m.width-dock.width)/2);
            const dy=edge-dock.height-10;
            if (dock.x!==dx || dock.y!==dy) dock.set_position(dx,dy);
            const bottom=!!(!Main.overview.visible && (first || (inside && y<edge &&
                (y>=edge-2 || (this.bottom && y>=dy-8 && x>=dx-24 && x<=dx+dock.width+24)))));
            if (bottom!==this.bottom) {
                this.bottom=bottom;
                this.slide(dock,bottom,dock.height+14);
            }
        }
        if (this.restore && now>=this.restore) this.resetCursor();
        if (!this.restore && this.iface.get_boolean('locate-pointer')) {
            this.history.push(x);
            if (this.history.length>9) this.history.shift();
            let turns=0,prev=0;
            for (let i=1;i<this.history.length;i++) {
                const d=this.history[i]-this.history[i-1];
                if (Math.abs(d)<24) continue;
                if (d*prev<0) turns++;
                prev=d;
            }
            if (turns>=3) {
                this.original=this.iface.get_int('cursor-size');
                this.zoom=Math.min(128,this.original*3);
                this.iface.set_int('cursor-size',this.zoom);
                this.restore=now+850000;
                this.history=[];
            }
        }
        return GLib.SOURCE_CONTINUE;
    }
    resetCursor() {
        if (this.restore && this.iface.get_int('cursor-size')===this.zoom)
            this.iface.set_int('cursor-size',this.original);
        this.restore=0;
    }
    disable() {
        GLib.Source.remove(this.timer);
        this.resetCursor();
        this.favorites.disconnect(this.changed);
        Main.layoutManager.disconnect(this.monitors);
        if (this.start) Main.layoutManager.disconnect(this.start);
        this.start=0;
        this.dock.destroy();
        this.brand.destroy();
        this.activities?.show();
        Main.panel.remove_style_class_name('coast-panel');
        this.panel.remove_transition('translation-y');
        this.panel.translation_y=0;
        this.top=undefined;
    }
}
