import Gio from 'gi://Gio';
import St from 'gi://St';
import GLib from 'gi://GLib';
import Clutter from 'gi://Clutter';
import * as Main from 'resource:///org/gnome/shell/ui/main.js';

function read(path) {
    const [ok,bytes]=GLib.file_get_contents(path);
    if (!ok) throw Error(path);
    return new TextDecoder().decode(bytes);
}
function box(style_class,vertical=false) {
    return new St.BoxLayout({style_class,vertical});
}
function label(text,style_class='') {
    return new St.Label({text,style_class});
}

export class Dashboard {
    constructor() {
        this.prefs=new Gio.Settings({schema_id:'org.crabos.desktop'});
        this.actor=box('widgets',true);
        Main.layoutManager._backgroundGroup.add_child(this.actor);
        this.calendar=box('coast-card',true);
        this.actor.add_child(this.calendar);
        const heading=box('month');
        this.title=label('Calendar');
        this.title.x_expand=true;
        heading.add_child(this.title);
        this.offset=0;
        for(const [delta,text] of [[-1,'‹'],[1,'›']]){
            const b=new St.Button({label:text,style_class:'month-button',can_focus:true});
            b.connect('clicked',()=>{this.offset+=delta;this.render();});
            heading.add_child(b);
        }
        this.removal(this.calendar,heading,'calendar');
        this.calendar.add_child(heading);
        this.grid=box('days',true);
        this.calendar.add_child(this.grid);
        this.render();
        const stats=box('coast-card',true);
        this.stats=stats;
        const top=box('month');
        const title=label('System');
        title.x_expand=true;
        top.add_child(title);
        this.removal(stats,top,'system');
        stats.add_child(top);
        this.line=new St.DrawingArea({style_class:'coast-line'});
        this.samples=Array(32).fill(0);
        this.line.connect('repaint',area=>{
            const [w,h]=area.get_surface_size();
            const ctx=area.get_context();
            ctx.setSourceRGBA(1,.46,.05,.97);
            ctx.setLineWidth(1.7);
            this.samples.forEach((v,i)=>ctx.lineTo(i*w/31,h-2-(h-4)*v));
            ctx.strokePreserve();
            ctx.lineTo(w,h);
            ctx.lineTo(0,h);
            ctx.setSourceRGBA(1,.43,.04,.16);
            ctx.fill();
            ctx.$dispose();
        });
        stats.add_child(this.line);
        this.values=['CPU','Memory'].map(name=>{
            const row=box('stat');
            const left=label(name);
            left.x_expand=true;
            row.add_child(left);
            const value=label('—');
            row.add_child(value);
            stats.add_child(row);
            return value;
        });
        this.actor.add_child(stats);
        this.watch=this.prefs.connect('changed',()=>this.place());
        this.place();
    }
    removal(card,heading,key){
        card.reactive=true;
        card.track_hover=true;
        const remove=new St.Button({label:'×',style_class:'month-button dismiss',accessible_name:'Remove '+key+' widget',opacity:0});
        card.connect('notify::hover',()=>remove.ease({opacity:card.hover?255:0,duration:130}));
        remove.connect('clicked',()=>this.prefs.set_boolean(key,false));
        heading.add_child(remove);
    }
    place(){
        const m=Main.layoutManager.primaryMonitor;
        if(!m)return;
        const scale=St.ThemeContext.get_for_stage(global.stage).scale_factor;
        this.calendar.visible=this.prefs.get_boolean('calendar');
        this.stats.visible=this.prefs.get_boolean('system');
        this.actor.visible=m.width/scale>=760 && m.height/scale>=540 && (this.calendar.visible || this.stats.visible);
        if(this.timer)GLib.Source.remove(this.timer);
        this.timer=0;
        if(this.actor.visible){
            this.update();
            this.timer=GLib.timeout_add_seconds(GLib.PRIORITY_LOW,this.stats.visible?3:60,()=>this.update());
        }
        this.actor.set_position(m.x+m.width-212*scale,m.y+54*scale);
    }
    render(){
        const now=new Date();
        this.date=now.toDateString();
        const first=new Date(now.getFullYear(),now.getMonth()+this.offset,1);
        this.title.text=this.offset?first.toLocaleDateString(undefined,{month:'short',year:'2-digit'}):'Calendar';
        this.grid.destroy_all_children();
        const last=new Date(first.getFullYear(),first.getMonth()+1,0).getDate();
        for(let week=-1; week*7<first.getDay()+last;week++){
            const row=box('week');
            for(let d=0;d<7;d++){
                const day=new Date(first.getFullYear(),first.getMonth(),week*7+d-first.getDay()+1);
                const style=week<0?'weekday':day.toDateString()===this.date?'today':day.getMonth()!==first.getMonth()?'outside':'';
                row.add_child(label(week<0?'SMTWTFS'[d]:String(day.getDate()),'day '+style));
            }
            this.grid.add_child(row);
        }
    }
    update(){
        if(this.date!==new Date().toDateString()){this.offset=0;this.render();}
        if(!this.actor.visible || !this.stats.visible)return GLib.SOURCE_CONTINUE;
        try{
            const numbers=read('/proc/stat').split('\n')[0].trim().split(/\s+/).slice(1,9).map(Number);
            const total=numbers.reduce((a,b)=>a+b,0), idle=numbers[3]+numbers[4];
            if(this.previous && total>this.previous.total){
                const busy=Math.max(0,Math.min(1,1-(idle-this.previous.idle)/(total-this.previous.total)));
                this.samples.shift();
                this.samples.push(busy);
                this.values[0].text=(100*busy).toFixed(1)+'%';
                this.line.queue_repaint();
            }
            this.previous={total,idle};
            const memory=read('/proc/meminfo');
            const available=Number(memory.match(/MemAvailable:\s+(\d+)/)[1]);
            const capacity=Number(memory.match(/MemTotal:\s+(\d+)/)[1]);
            this.values[1].text=(100*(1-available/capacity)).toFixed(1)+'%';
        }catch{this.values.forEach(v=>v.text='—');}
        return GLib.SOURCE_CONTINUE;
    }
    destroy(){this.prefs.disconnect(this.watch);if(this.timer)GLib.Source.remove(this.timer);this.actor.destroy();}
}
