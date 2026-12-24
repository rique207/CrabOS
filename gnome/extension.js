import * as Weather from 'resource:///org/gnome/shell/misc/weather.js';
import GObject from 'gi://GObject';
import {Dashboard} from './widgets.js';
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
        const glyph=new St.Icon({icon_name:'weather-clear-symbolic',style:'color:#ffa916;',icon_size:22});
        const forecast=new St.Label({text:'Weather',y_align:Clutter.ActorAlign.CENTER});
        this.brand.add_child(glyph);
        this.brand.add_child(forecast);
        this.weatherButton=new St.Button({child:this.brand,style_class:'panel-button'});
        Main.panel._leftBox.insert_child_at_index(this.weatherButton,0);
        const weather=Main.panel.statusArea.dateMenu._weather?._weatherClient ?? new Weather.WeatherClient();
        this.weather=weather;
        this.weatherButton.connect('clicked',()=>weather.activateApp());
        const sync=()=>{
            const info=weather.info;
            const ready=weather.hasLocation && info?.is_valid();
            glyph.icon_name=ready?info.get_symbolic_icon_name():'weather-clear-symbolic';
            forecast.text=ready?info.get_temp()+'  '+info.get_sky():'Weather';
        };
        this.forecast=weather.connect('changed',sync);
        sync();
        this.activities = Main.panel.statusArea.activities?.container;
        this.activities?.hide();
        this.dock = new St.BoxLayout({style_class:'coast-dock',reactive:true});
        Main.layoutManager.addChrome(this.dock,{affectsStruts:false,trackFullscreen:false});
        this.favorites = Favorites.getAppFavorites();
        this.changed = this.favorites.connect('changed',()=>this.populate());
        this.monitors = Main.layoutManager.connect('monitors-changed',()=>{this.populate();this.dashboard?.place();});
        this.iface = new Gio.Settings({schema_id:'org.gnome.desktop.interface'});
        this.oldOverlay=GObject.signal_handler_find(global.display,{signalId:'overlay-key'});
        if(this.oldOverlay)GObject.signal_handler_block(global.display,this.oldOverlay);
        this.overlay=global.display.connect('overlay-key',()=>this.search());
        // Skip live backdrop filters on machines without a GPU render node.
        if (GLib.file_test('/dev/dri/renderD128',GLib.FileTest.EXISTS)) {
            for(const actor of [this.dock,Main.panel]){
                actor.add_effect_with_name('coast-blur',new Shell.BlurEffect({
                    mode:Shell.BlurMode.BACKGROUND,radius:20,brightness:.86
                }));
            }
        }
        this.populate();
        this.dashboard=new Dashboard();
        this.history=[];
        this.grace = GLib.get_monotonic_time()+3500000;
        this.timer = GLib.timeout_add(GLib.PRIORITY_DEFAULT,65,()=>this.tick());
        if (Main.layoutManager._startingUp)
            this.start = Main.layoutManager.connect('startup-complete',()=>Main.overview.hide());
    }
    search(){
        if(Main.overview.visible)Main.overview.hide();
        const focus=global.display.focus_window;
        if(focus?.get_gtk_application_id()==='org.crabos.Search'){
            focus.delete(global.get_current_time());
            return;
        }
        try{
            const launcher=Gio.AppInfo.create_from_commandline('/usr/local/bin/crab-settings --search','Search',Gio.AppInfoCreateFlags.SUPPORTS_STARTUP_NOTIFICATION);
            launcher.launch([],global.create_app_launch_context(0,-1));
        }catch(e){console.error(e);Main.overview.show();}
    }
    motion(b){
        b.set_pivot_point(.5,.8);
        b.connect('notify::hover',()=>{
            const scale=b.hover?1.14:1;
            b.ease({scale_x:scale,scale_y:scale,translation_y:b.hover?-6:0,duration:185,mode:Clutter.AnimationMode.EASE_OUT_CUBIC});
        });
    }
    populate() {
        this.dock.destroy_all_children();
        const apps = [...this.favorites.getFavorites()];
        const installer = Shell.AppSystem.get_default().lookup_app('crab-install.desktop');
        if (installer) apps.push(installer);
        const width = Main.layoutManager.primaryMonitor?.width ?? 1024;
        const size = Math.max(20,Math.min(58,Math.round(width*.039),Math.floor((width-60)/(apps.length+1))-34));
        const start=new St.Button({child:new St.Icon({icon_name:'coast-crab',icon_size:size}),style_class:'coast-app',accessible_name:'Search apps',track_hover:true});
        start.connect('clicked',()=>this.search());
        this.motion(start);
        start.set_style('padding-bottom: 16px;');
        this.dock.add_child(start);
        for (const app of apps) {
            const tile=new St.BoxLayout({vertical:true});
            const picture=app.create_icon_texture(size);
            picture.x_align=Clutter.ActorAlign.CENTER;
            tile.add_child(picture);
            const indicator=new St.Widget({x_align:Clutter.ActorAlign.CENTER,style_class:'coast-dot'});
            tile.add_child(indicator);
            const b = new St.Button({child:tile,accessible_name:app.get_name(),
                style_class:'coast-app',can_focus:true,track_hover:true});
            this.motion(b);
            b.connect('clicked',()=>{
                app.activate();
                b.ease({translation_y:-12,duration:120,onComplete:()=>b.ease({translation_y:0,duration:240,mode:Clutter.AnimationMode.EASE_OUT_BOUNCE})});
            });
            const sync=()=>{
                indicator.opacity=app.get_n_windows()?255:0;
                indicator.set_style_class_name(global.display.focus_window && app.get_windows().includes(global.display.focus_window)?'coast-dot focused':'coast-dot');
            };
            const focusId=global.display.connect('notify::focus-window',sync);
            b.connect('destroy',()=>global.display.disconnect(focusId));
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
            const dy=edge-dock.height-15;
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
        global.display.disconnect(this.overlay);
        if(this.oldOverlay)GObject.signal_handler_unblock(global.display,this.oldOverlay);
        this.dashboard?.destroy();
        this.dock.destroy();
        this.weather.disconnect(this.forecast);
        this.weatherButton.destroy();
        this.activities?.show();
        Main.panel.remove_effect_by_name('coast-blur');
        Main.panel.remove_style_class_name('coast-panel');
        this.panel.remove_transition('translation-y');
        this.panel.translation_y=0;
        this.top=undefined;
    }
}
