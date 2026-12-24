use gtk::{gio,glib,prelude::*, Align, Box as Row, Button, Label, Orientation::{Horizontal,Vertical}, Application, ApplicationWindow};
use std::{process::Command,rc::Rc,cell::Cell,time::Duration};

fn icon(name:&str,size:i32)->gtk::Image {
    let i=gtk::Image::from_icon_name(name);
    i.set_pixel_size(size);
    i
}
fn label(text:&str)->Label {
    let l=Label::new(Some(text));
    l.set_hexpand(true);
    l.set_xalign(0.);
    l
}
fn launch(bin:&str,args:&[&str]){
    match Command::new(bin).args(args).spawn(){
        Ok(mut child)=>{std::thread::spawn(move ||{let _=child.wait();});},
        Err(e)=>eprintln!("{bin}: {e}"),
    }
}
fn toggle(value:bool, change:impl Fn(bool)+'static)->gtk::Switch {
    let s=gtk::Switch::new();
    s.set_valign(Align::Center);
    s.set_active(value);
    s.connect_active_notify(move |s|change(s.is_active()));
    s
}
fn card(parent:&Row,title:&str,image:&str,control:&impl IsA<gtk::Widget>){
    let r=Row::new(Horizontal,15);
    r.add_css_class("card");
    r.append(&icon(image,23));
    r.append(&label(title));
    control.set_valign(Align::Center);
    r.append(control);
    parent.append(&r);
}
fn desktop_options(win:&ApplicationWindow) {
    let dialog=gtk::Window::builder().transient_for(win).modal(true)
        .title("Desktop").default_width(430).resizable(false).build();
    dialog.add_css_class("settings");
    let col=Row::new(Vertical,8);
    col.add_css_class("options");
    let widgets=gio::Settings::new("org.crabos.desktop");
    for (name,key,img) in [("Calendar","calendar","x-office-calendar-symbolic"),("System monitor","system","utilities-system-monitor-symbolic")]{
        let control=gtk::Switch::new();
        widgets.bind(key,&control,"active").build();
        card(&col,name,img,&control);
    }
    let note=label("Optional icons for folders and third-party apps");
    note.set_margin_top(12);
    col.append(&note);
    let links=Row::new(Horizontal,6);
    links.append(&gtk::LinkButton::with_label("https://macosicons.com/","macOSicons"));
    links.append(&gtk::LinkButton::with_label("https://github.com/sameerasw/mac-icons","sameerasw"));
    col.append(&links);
    let actions=Row::new(Horizontal,6);
    let get=Button::with_label("Download & apply");
    get.add_css_class("current");
    let reset=Button::with_label("Use CrabOS icons");
    let status=label("");
    status.set_wrap(true);
    let msg=status.clone();
    reset.connect_clicked(move |_|{
        let ui=gio::Settings::new("org.gnome.desktop.interface");
        if ui.set_string("icon-theme","Adwaita").is_ok(){msg.set_text("CrabOS icons restored.");}
    });
    let text=status.clone();
    let reset_ref=reset.clone();
    get.connect_clicked(move |b|{
        text.set_text("Downloading and verifying…");
        b.set_sensitive(false);
        reset_ref.set_sensitive(false);
        let b=b.clone();
        let other=reset_ref.clone();
        let message=text.clone();
        glib::MainContext::default().spawn_local(async move{
            let ok=match gio::Subprocess::newv(&[std::ffi::OsStr::new("/usr/local/bin/coast-icons")],gio::SubprocessFlags::NONE){
                Ok(p)=>p.wait_check_future().await.is_ok(),
                Err(_)=>false,
            };
            message.set_text(if ok{"Icon pack applied."}else{"Download failed. Check your connection."});
            b.set_sensitive(true);
            other.set_sensitive(true);
        });
    });
    actions.append(&get);
    actions.append(&reset);
    col.append(&actions);
    col.append(&status);
    dialog.set_child(Some(&col));
    dialog.present();
}

fn settings(win:&ApplicationWindow) {
    let prefs=gio::Settings::new("org.gnome.desktop.interface");
    let root=Row::new(Horizontal,0);
    let nav=Row::new(Vertical,3);
    nav.add_css_class("rail");
    nav.set_width_request(214);
    let filter=gtk::Entry::new();
    filter.set_width_chars(12);
    filter.set_max_width_chars(18);
    filter.set_icon_from_icon_name(gtk::EntryIconPosition::Primary,Some("system-search-symbolic"));
    filter.set_placeholder_text(Some("Search"));
    nav.append(&filter);
    for (name,img,panel) in [
        ("System","computer","system"),("Display","video-display","display"),
        ("Personalization","applications-graphics",""),("Desktop","user-desktop","widgets"),("Network","network-wireless","network"),
        ("Bluetooth","bluetooth","bluetooth"),("Accounts","avatar-default","user-accounts"),
        ("Applications","view-grid","applications"),("Keyboard","input-keyboard","keyboard"),
        ("System Update","view-refresh","updates"),("All Settings","preferences-system","all")] {
        let b=Button::new();
        let row=Row::new(Horizontal,14);
        row.append(&icon(&format!("{img}-symbolic"),20));
        row.append(&label(name));
        b.set_child(Some(&row));
        if panel.is_empty(){b.add_css_class("current");}
        let entry=filter.downgrade();
        let parent=win.downgrade();
        b.connect_clicked(move |_| match panel {
            "widgets"=>if let Some(window)=parent.upgrade(){desktop_options(&window)},
            ""=>if let Some(e)=entry.upgrade(){e.set_text("")},
            "updates"=>launch("gnome-software",&["--mode=updates"]),
            "all"=>launch("gnome-control-center",&[]),
            _=>launch("gnome-control-center",&[panel])
        });
        nav.append(&b);
        let weak=b.downgrade();
        filter.connect_changed(move |e|if let Some(b)=weak.upgrade(){
            b.set_visible(name.to_lowercase().contains(&e.text().to_lowercase()));
        });
    }
    root.append(&nav);
    let body=Row::new(Vertical,6);
    body.add_css_class("body");
    body.set_hexpand(true);
    let header=gtk::WindowHandle::new();
    let title=gtk::CenterBox::new();
    title.add_css_class("title-strip");
    let heading=Label::new(Some("Settings"));
    heading.set_margin_end(224);
    title.set_center_widget(Some(&heading));
    let controls=gtk::WindowControls::new(gtk::PackType::End);
    controls.set_decoration_layout(Some(":minimize,maximize,close"));
    title.set_end_widget(Some(&controls));
    header.set_child(Some(&title));
    body.append(&header);
    let p=prefs.clone();
    card(&body,"Dark theme","weather-clear-night-symbolic",&toggle(p.string("color-scheme")=="prefer-dark",move |active|{
        let _=p.set_string("color-scheme",if active{"prefer-dark"}else{"default"});
    }));
    let colors=["orange","blue","teal","green","yellow","red","pink","purple","slate"];
    let picker=gtk::MenuButton::new();
    picker.set_width_request(170);
    picker.add_css_class("swatch");
    picker.add_css_class(&prefs.string("accent-color"));
    let menu=gtk::Popover::new();
    let choices=Row::new(Horizontal,4);
    for c in colors {
        let b=Button::new();
        b.add_css_class(c);
        b.set_tooltip_text(Some(c));
        let p=prefs.clone();
        let weak=picker.downgrade();
        b.connect_clicked(move |_|if let Some(picker)=weak.upgrade(){
            picker.remove_css_class(&p.string("accent-color"));
            if p.set_string("accent-color",c).is_ok(){picker.add_css_class(c);}
            picker.popdown();
        });
        choices.append(&b);
    }
    menu.set_child(Some(&choices));
    picker.set_popover(Some(&menu));
    card(&body,"Colors","applications-graphics-symbolic",&picker);
    let reset=Button::new();
    let thumb=gtk::Picture::for_filename("/usr/share/crabos/thumb.png");
    thumb.set_size_request(70,38);
    reset.set_child(Some(&thumb));
    reset.add_css_class("preview");
    reset.set_tooltip_text(Some("Restore the Coast wallpaper"));
    reset.connect_clicked(|_|{
        let bg=gio::Settings::new("org.gnome.desktop.background");
        for key in ["picture-uri","picture-uri-dark"]{
            let _=bg.set_string(key,"file:///usr/share/crabos/Night.png");
        }
    });
    card(&body,"Wallpaper","image-x-generic-symbolic",&reset);
    let font=gtk::FontButton::new();
    font.set_font(&prefs.string("font-name"));
    let p=prefs.clone();
    font.connect_font_set(move |f|if let Some(name)=f.font(){let _=p.set_string("font-name",&name);});
    card(&body,"Font","font-x-generic-symbolic",&font);
    let cursor=gtk::DropDown::from_strings(&["Arrow","Dot","Classic"]);
    let themes=["CrabArrow","CrabDot","Adwaita"];
    cursor.set_selected(themes.iter().position(|v|prefs.string("cursor-theme")==*v).unwrap_or(0) as u32);
    let p=prefs.clone();
    cursor.connect_selected_notify(move |c|if let Some(v)=themes.get(c.selected() as usize){let _=p.set_string("cursor-theme",v);});
    card(&body,"Pointer","input-mouse-symbolic",&cursor);
    for (title,key,img) in [("Shake to find pointer","locate-pointer","find-location-symbolic"),("Animations","enable-animations","media-playback-start-symbolic")]{
        let p=prefs.clone();
        card(&body,title,img,&toggle(p.boolean(key),move |value|{let _=p.set_boolean(key,value);}));
    }
    let sound=gtk::Scale::with_range(Horizontal,0.,100.,1.);
    sound.set_width_request(205);
    if let Some(level)=Command::new("wpctl").args(["get-volume","@DEFAULT_AUDIO_SINK@"]).output().ok()
        .and_then(|o|String::from_utf8_lossy(&o.stdout).split_whitespace().nth(1)?.parse::<f64>().ok()){
        sound.set_value(level*100.);
        let pending=Rc::new(Cell::new(false));
        sound.connect_value_changed(move |s|{
            if pending.replace(true){return}
            let pending=pending.clone();
            let slider=s.clone();
            glib::timeout_add_local_once(Duration::from_millis(70),move ||{
                pending.set(false);
                launch("wpctl",&["set-volume","@DEFAULT_AUDIO_SINK@",&format!("{:.0}%",slider.value())]);
            });
        });
        card(&body,"Volume","audio-volume-high-symbolic",&sound);
    }else{
        let b=Button::with_label("Sound settings");
        b.connect_clicked(|_|launch("gnome-control-center",&["sound"]));
        card(&body,"Sound","audio-volume-high-symbolic",&b);
    }
    root.append(&body);
    win.set_default_size(808,484);
    win.set_child(Some(&root));
    win.add_css_class("settings");
}
fn search(win:&ApplicationWindow) {
    win.add_css_class("spot");
    win.set_decorated(false);
    win.set_resizable(false);
    let col=Row::new(Vertical,0);
    let field=gtk::Entry::new();
    field.set_placeholder_text(Some("Search apps"));
    field.set_icon_from_icon_name(gtk::EntryIconPosition::Primary,Some("system-search-symbolic"));
    field.set_width_request(590);
    col.append(&field);
    let list=gtk::ListBox::new();
    list.set_activate_on_single_click(true);
    let reveal=gtk::Revealer::new();
    reveal.set_transition_duration(160);
    reveal.set_transition_type(gtk::RevealerTransitionType::SlideDown);
    reveal.set_child(Some(&list));
    col.append(&reveal);
    let mut apps:Vec<_>=gio::AppInfo::all().into_iter().filter(|a|a.should_show()).collect();
    apps.sort_by_key(|a|a.display_name().to_lowercase());
    let results=list.clone();
    field.connect_changed(move |entry|{
        while let Some(child)=results.first_child(){results.remove(&child);}
        let q=entry.text().trim().to_lowercase();
        if q.is_empty(){reveal.set_reveal_child(false);return}
        let mut hits:Vec<_>=apps.iter().filter(|a|a.display_name().to_lowercase().contains(&q)
            ||a.id().is_some_and(|id|id.to_lowercase().contains(&q))).collect();
        hits.sort_by_key(|a|!a.display_name().to_lowercase().starts_with(&q));
        for app in hits.iter().take(6){
            let row=Row::new(Horizontal,15);
            if let Some(i)=app.icon(){
                let image=gtk::Image::from_gicon(&i);
                image.set_pixel_size(32);
                row.append(&image);
            }
            row.append(&label(&app.display_name()));
            let item=gtk::ListBoxRow::new();
            let target:gio::AppInfo=(*app).clone();
            let button=Button::new();
            button.set_child(Some(&row));
            item.set_child(Some(&button));
            button.connect_clicked(move |item|{
                if target.launch(&[],None::<&gio::AppLaunchContext>).is_ok(){
                    if let Some(w)=item.root().and_downcast::<gtk::Window>(){w.close();}
                }
            });
            results.append(&item);
        }
        if hits.is_empty(){
            let empty=Label::new(Some("No apps found"));
            empty.set_margin_top(10);
            empty.set_margin_bottom(10);
            results.append(&empty);
        }
        reveal.set_reveal_child(true);
        if let Some(first)=results.row_at_index(0){results.select_row(Some(&first));}
    });
    
    let results=list.clone();
    field.connect_activate(move |_|if let Some(row)=results.selected_row(){if let Some(b)=row.child().and_downcast::<Button>(){b.emit_clicked()}});
    let keys=gtk::EventControllerKey::new();
    let weak=win.downgrade();
    keys.connect_key_pressed(move |_,key,_,_|{
        use gtk::gdk::Key;
        if key==Key::Escape {
            if let Some(w)=weak.upgrade(){w.close();}
        }else if key==Key::Down || key==Key::Up {
            let idx=list.selected_row().map_or(0,|r|r.index());
            if let Some(row)=list.row_at_index(idx+if key==Key::Down{1}else{-1}){list.select_row(Some(&row));}
        }else{return glib::Propagation::Proceed}
        glib::Propagation::Stop
    });
    win.add_controller(keys);
    win.set_child(Some(&col));
    win.set_focus_visible(true);
    gtk::prelude::GtkWindowExt::set_focus(win,Some(&field));
    win.connect_is_active_notify(|w|if !w.is_active(){w.close()});
}

fn main(){
    let find=std::env::args().any(|a|a=="--search");
    let check=std::env::args().any(|a|a=="--check");
    let app=Application::builder().application_id(if find{"org.crabos.Search"}else{"org.crabos.Settings"}).build();
    app.connect_activate(move |app|{
        if let Some(existing)=app.active_window(){existing.present();return}
        let style=gtk::CssProvider::new();
        style.load_from_data(include_str!("../glass.css"));
        gtk::style_context_add_provider_for_display(&gtk::gdk::Display::default().unwrap(),&style,800);
        let win=ApplicationWindow::builder().application(app).title(if find{"Search apps"}else{"Settings"}).build();
        if find{search(&win)}else{
            let spacer=Row::new(Horizontal,0);
            spacer.set_visible(false);
            win.set_titlebar(Some(&spacer));
            settings(&win)
        }
        let animate=!check && gio::Settings::new("org.gnome.desktop.interface").boolean("enable-animations");
        if animate {
            win.set_opacity(0.1);
            let start=std::time::Instant::now();
            win.add_tick_callback(move |widget,_|{
                let t=(start.elapsed().as_secs_f64()/0.18).min(1.0);
                widget.set_opacity(1.0-0.9*(1.0-t).powi(3));
                if t>=1.0 {glib::ControlFlow::Break}else{glib::ControlFlow::Continue}
            });
        }
        win.present();
        if check{win.close();}
    });
    app.run_with_args(&["crab-settings"]);
}
