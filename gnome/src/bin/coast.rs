#[path="../theme.rs"] mod theme;
use gtk::{gio,glib,prelude::*,Align,Application,ApplicationWindow,Box as Row,Button,Label,Orientation::{Horizontal,Vertical}};
use gtk4_layer_shell::{LayerShell,Edge,Layer};
use std::{fs,cell::Cell,rc::Rc,time::Duration};

fn run(bin:&str,args:&[&str]){
    let mut argv=vec![std::ffi::OsStr::new(bin)];
    argv.extend(args.iter().map(std::ffi::OsStr::new));
    if let Err(e)=gio::Subprocess::newv(&argv,gio::SubprocessFlags::NONE){eprintln!("{e}");}
}
fn action(title:&str,bin:&'static str,args:&'static [&'static str])->Button{
    let b=Button::with_label(title);
    b.connect_clicked(move |_|run(bin,args));
    b
}
fn layer(app:&Application,name:&str,l:Layer,edges:&[Edge])->ApplicationWindow{
    let w=ApplicationWindow::builder().application(app).decorated(false).build();
    w.init_layer_shell();
    w.set_namespace(name);
    w.set_layer(l);
    for e in edges {w.set_anchor(*e,true);}
    w.add_css_class("coast");
    w
}
fn panel(app:&Application){
    let win=layer(app,"coast-panel",Layer::Top,&[Edge::Left,Edge::Right,Edge::Top]);
    win.set_exclusive_zone(38);
    let bar=gtk::CenterBox::new();
    bar.add_css_class("bar");
    let left=Row::new(Horizontal,4);
    let menu=gtk::MenuButton::builder().label("CrabOS").build();
    let pop=gtk::Popover::new();
    let items=Row::new(Vertical,3);
    items.append(&action("Find apps","crab-desktop",&["--search"]));
    items.append(&action("Desktop & widgets","crab-desktop",&["--widgets"]));
    items.append(&action("Software Update","crab-desktop",&[]));
    items.append(&action("Lock","coast-lock",&[]));
    items.append(&action("Sign out","labwc",&["-e"]));
    items.append(&action("Suspend","systemctl",&["suspend"]));
    items.append(&action("Shut down","systemctl",&["poweroff"]));
    pop.set_child(Some(&items));
    menu.set_popover(Some(&pop));
    left.append(&menu);
    let media=gtk::MenuButton::new();
    let controls=gtk::Popover::new();
    let row=Row::new(Horizontal,6);
    row.append(&action("Previous","playerctl",&["previous"]));
    row.append(&action("Play / Pause","playerctl",&["play-pause"]));
    row.append(&action("Next","playerctl",&["next"]));
    controls.set_child(Some(&row));
    media.set_popover(Some(&controls));
    media.set_visible(false);
    left.append(&media);
    glib::MainContext::default().spawn_local(async move{
        let args=["playerctl","--follow","metadata","--format","{{artist}} · {{title}}"];
        if let Ok(p)=gio::Subprocess::newv(&args.iter().map(std::ffi::OsStr::new).collect::<Vec<_>>(),gio::SubprocessFlags::STDOUT_PIPE){
            let input=gio::DataInputStream::new(&p.stdout_pipe().unwrap());
            while let Ok(Some(line))=input.read_line_utf8_future(glib::Priority::DEFAULT).await{
                media.set_visible(!line.is_empty());
                media.set_label(&format!("♫  {}",line.chars().take(28).collect::<String>()));
            }
            media.set_visible(false);
        }
    });
    bar.set_start_widget(Some(&left));
    let clock=Label::new(None);
    bar.set_center_widget(Some(&clock));
    let refresh=move ||{if let Ok(now)=glib::DateTime::now_local(){clock.set_label(&now.format("%a  %d %b     %H:%M").unwrap());}glib::ControlFlow::Continue};
    let _=refresh();
    glib::timeout_add_seconds_local(10,refresh);
    let right=Row::new(Horizontal,2);
    for (name,cmd,args) in [
        ("network-wireless-symbolic","alacritty",&["-e","nmtui"][..]),
        ("bluetooth-symbolic","blueman-manager",&[][..]),
        ("audio-volume-high-symbolic","pavucontrol",&[][..]),
        ("system-lock-screen-symbolic","coast-lock",&[][..])
    ]{
        let b=action("",cmd,args);
        b.set_icon_name(name);
        b.set_tooltip_text(Some(cmd));
        right.append(&b);
    }
    bar.set_end_widget(Some(&right));
    win.set_child(Some(&bar));win.present();
}
fn dock(app:&Application){
    let win=layer(app,"coast-dock",Layer::Overlay,&[Edge::Bottom]);
    let col=Row::new(Vertical,0);
    let reveal=gtk::Revealer::new();
    reveal.set_transition_duration(225);
    reveal.set_transition_type(gtk::RevealerTransitionType::SlideUp);
    let row=Row::new(Horizontal,10);
    row.add_css_class("dock");
    for (name,icon,cmd,args) in [
        ("Search","system-search","crab-desktop",&["--search"][..]),
        ("Files","coast-files","crab-desktop",&["--files"][..]),
        ("Firefox","firefox-esr","firefox-esr",&[][..]),
        ("Software","org.gnome.Software","gnome-software",&[][..]),
        ("Desktop","preferences-desktop","crab-desktop",&["--widgets"][..]),
        ("Editor","accessories-text-editor","crab-desktop",&["--editor"][..]),
        ("Terminal","Alacritty","alacritty",&[][..]),
        ("Install","drive-harddisk","crabos-install",&[][..])
    ]{
        if name=="Install" && !std::path::Path::new("/run/live/medium").exists(){continue;}
        let b=action("",cmd,args);
        let fallback=match icon{
            "coast-files"=>"folder","preferences-desktop"=>"preferences-system-symbolic",_=>icon
        };
        let image=gtk::Image::from_icon_name(fallback);
        let prefs=gio::Settings::new("org.gnome.desktop.interface");
        let reload=move |image:&gtk::Image|{
            let path=glib::user_data_dir().join("icons/CoastPersonal/scalable").join(format!("{icon}.png"));
            if prefs.string("icon-theme")=="CoastPersonal" && path.exists(){
                image.set_from_file(Some(path));
                image.set_pixel_size(58);
            }else{
                image.set_icon_name(Some(fallback));
                image.set_pixel_size(44);
            }
        };
        reload(&image);
        let target=image.clone();
        let mut last=None;
        glib::timeout_add_seconds_local(4,move ||{
            let path=glib::user_data_dir().join("icons/CoastPersonal/scalable").join(format!("{icon}.png"));
            let state=(gtk::Settings::default().and_then(|s|s.gtk_icon_theme_name()),path.exists());
            if last.as_ref()!=Some(&state){reload(&target);last=Some(state);}
            glib::ControlFlow::Continue
        });
        image.set_size_request(58,58);
        b.set_child(Some(&image));
        b.set_tooltip_text(Some(name));
        row.append(&b);
    }
    reveal.set_child(Some(&row));
    col.append(&reveal);
    let edge=Row::new(Horizontal,0);
    edge.set_size_request(580,4);
    col.append(&edge);
    let motion=gtk::EventControllerMotion::new();
    let show=reveal.clone();
    motion.connect_enter(move |_,_,_|show.set_reveal_child(true));
    let hide=reveal.clone();
    motion.connect_leave(move |m|{
        let m=m.clone();let h=hide.clone();
        glib::timeout_add_local_once(Duration::from_millis(330),move ||if !m.contains_pointer(){h.set_reveal_child(false)});
    });
    col.add_controller(motion.clone());
    win.set_child(Some(&col));win.present();
    reveal.set_reveal_child(true);
    glib::timeout_add_seconds_local_once(4,move ||if !motion.contains_pointer(){reveal.set_reveal_child(false)});
}
fn widgets(app:&Application){
    let win=layer(app,"coast-widgets",Layer::Bottom,&[Edge::Top,Edge::Right]);
    win.set_margin(Edge::Top,18);win.set_margin(Edge::Right,18);
    let col=Row::new(Vertical,14);
    let prefs=gio::Settings::new("org.crabos.desktop");
    let stats=Label::new(None);
    let graph=gtk::DrawingArea::new();
    graph.set_content_height(54);
    let history=Rc::new(std::cell::RefCell::new([0f64;36]));
    let values=history.clone();
    graph.set_draw_func(move |widget,c,w,h|{
        let rgba=widget.style_context().lookup_color("accent_color").unwrap_or(gtk::gdk::RGBA::new(1.0,0.46,0.0,1.0));
        let color=|a|c.set_source_rgba(rgba.red() as f64,rgba.green() as f64,rgba.blue() as f64,a);
        c.set_line_width(2.);
        for (i,p) in values.borrow().iter().enumerate(){
            c.line_to(i as f64*w as f64/35., h as f64-2.-p*(h-4) as f64);
        }
        color(1.);let _=c.stroke_preserve();
        c.line_to(w as f64,h as f64);c.line_to(0.,h as f64);
        color(0.16);let _=c.fill();
    });
    for (key,title) in [("calendar","Calendar"),("system","System")]{
        let card=Row::new(Vertical,7);
        card.add_css_class("tile");
        let heading=Row::new(Horizontal,5);
        let label=Label::new(Some(title));label.set_hexpand(true);label.set_halign(Align::Start);
        heading.append(&label);
        let close=Button::with_label("×");let p=prefs.clone();
        close.connect_clicked(move |_|{let _=p.set_boolean(key,false);});
        heading.append(&close);card.append(&heading);
        if key=="calendar"{card.append(&gtk::Calendar::new());}else{card.append(&graph);card.append(&stats);}
        prefs.bind(key,&card,"visible").get_only().build();
        col.append(&card);
    }
    let prev=Rc::new(Cell::new((0u64,0u64)));
    glib::timeout_add_seconds_local(3,move ||{
        if prefs.boolean("system"){
            let cpu:Vec<u64>=fs::read_to_string("/proc/stat").unwrap_or_default().split_whitespace().skip(1).take(8).filter_map(|s|s.parse().ok()).collect();
            let mem:Vec<u64>=fs::read_to_string("/proc/meminfo").unwrap_or_default().lines().take(3).filter_map(|s|s.split_whitespace().nth(1)?.parse().ok()).collect();
            if cpu.len()==8 && mem.len()==3{
                let total=cpu.iter().sum::<u64>();let idle=cpu[3]+cpu[4];
                let (t,i)=prev.replace((total,idle));
                let mut points=history.borrow_mut();
                points.rotate_left(1);
                points[35]=(1.-idle.saturating_sub(i) as f64/total.saturating_sub(t).max(1) as f64).clamp(0.,1.);
                graph.queue_draw();
                stats.set_label(&format!("CPU    {:.1}%        RAM    {:.1}%",100.-100.*idle.saturating_sub(i) as f64/total.saturating_sub(t).max(1) as f64,100.-100.*mem[2] as f64/mem[0] as f64));
            }
        }
        glib::ControlFlow::Continue
    });
    win.set_child(Some(&col));win.present();
}
fn main(){
    let app=Application::builder().application_id("org.crabos.Coast").build();
    app.connect_activate(|app|{
        let style=gtk::CssProvider::new();
        style.load_from_data(include_str!("../../coast.css"));
        gtk::style_context_add_provider_for_display(&gtk::gdk::Display::default().unwrap(),&style,800);
        theme::install();panel(app);dock(app);widgets(app);
    });
    app.run();
}
