mod theme;
use gtk::{gio,glib,prelude::*, Align, Box as Row, Button, Label, Orientation::{Horizontal,Vertical}, Application, ApplicationWindow};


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
    let dialog=win;
    dialog.set_title(Some("Desktop"));
    dialog.set_default_size(710,410);
    dialog.add_css_class("settings");
    let col=Row::new(Vertical,8);
    col.add_css_class("options");
    let widgets=gio::Settings::new("org.crabos.desktop");
    for (name,key,img) in [("Calendar","calendar","x-office-calendar-symbolic"),("System monitor","system","utilities-system-monitor-symbolic")]{
        let control=gtk::Switch::new();
        widgets.bind(key,&control,"active").build();
        card(&col,name,img,&control);
    }
    let wall=gtk::DropDown::from_strings(&["Night","Day","Lake","Dunes","Pacific"]);
    let names=["Night","Day","Lake","Dunes","Pacific"];
    wall.set_selected(names.iter().position(|v|widgets.string("wallpaper")==*v).unwrap_or(0) as u32);
    wall.connect_selected_notify(move |s|if let Some(v)=names.get(s.selected() as usize){let _=widgets.set_string("wallpaper",v);});
    card(&col,"Wallpaper","image-x-generic-symbolic",&wall);
    let colors=["orange","blue","teal","green","yellow","red","pink","purple","slate"];
    let picker=gtk::DropDown::from_strings(&colors);
    let ui=gio::Settings::new("org.gnome.desktop.interface");
    picker.set_selected(colors.iter().position(|v|ui.string("accent-color")==*v).unwrap_or(0) as u32);
    picker.connect_selected_notify(move |s|if let Some(v)=colors.get(s.selected() as usize){let _=ui.set_string("accent-color",v);});
    card(&col,"Accent","applications-graphics-symbolic",&picker);
    let note=label("App icons");
    note.set_margin_top(12);
    col.append(&note);
    let links=Row::new(Horizontal,6);
    links.append(&gtk::LinkButton::with_label("https://macosicons.com/","macOSicons"));
    col.append(&links);
    let actions=Row::new(Horizontal,6);
    let get=Button::with_label("Download & apply");
    get.add_css_class("current");
    let reset=Button::with_label("Use defaults");
    let status=label("");
    status.set_wrap(true);
    let msg=status.clone();
    reset.connect_clicked(move |_|{
        let ui=gio::Settings::new("org.gnome.desktop.interface");
        if ui.set_string("icon-theme","Adwaita").is_ok(){msg.set_text("Default icons restored.");}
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
            message.set_text(if ok{"Icon pack applied."}else{"Some icons unavailable. Check your connection."});
            b.set_sensitive(true);
            other.set_sensitive(true);
        });
    });
    actions.append(&get);
    actions.append(&reset);
    col.append(&actions);
    col.append(&status);
    let preview=gtk::Picture::for_filename("/usr/share/crabos/Night.png");
    preview.set_can_shrink(true);
    preview.set_height_request(108);
    let thumb=preview.clone();
    let redraw=move |w:&gtk::DropDown|{
        let name=names.get(w.selected() as usize).unwrap_or(&"Night");
        let suffix=if w.selected()>1 {"-0"}else{""};
        preview.set_filename(Some(format!("/usr/share/crabos/{name}{suffix}.png")));
    };
    redraw(&wall);
    wall.connect_selected_notify(redraw);
    let animations=gtk::Switch::new();
    gio::Settings::new("org.gnome.desktop.interface").bind("enable-animations",&animations,"active").build();
    card(&col,"Animations","media-playback-start-symbolic",&animations);
    let pages=gtk::Stack::new();
    pages.set_transition_type(gtk::StackTransitionType::Crossfade);
    pages.set_hexpand(true);
    let appearance=Row::new(Vertical,8);
    let extras=Row::new(Vertical,8);
    for page in [&appearance,&extras]{page.add_css_class("options");}
    for i in 0..4 {
        if let Some(child)=col.first_child(){
            col.remove(&child);
            if i<2 {extras.append(&child);}else{appearance.append(&child);}
        }
    }
    let frame=gtk::ScrolledWindow::builder().min_content_height(108).max_content_height(108).hscrollbar_policy(gtk::PolicyType::Never).vscrollbar_policy(gtk::PolicyType::Never).child(&thumb).build();
    appearance.prepend(&frame);
    if let Some(anim)=col.last_child(){col.remove(&anim);appearance.append(&anim);}
    pages.add_titled(&appearance,Some("appearance"),"Personalization");
    pages.add_titled(&extras,Some("widgets"),"Widgets");
    pages.add_titled(&col,Some("icons"),"App icons");
    let side=gtk::StackSidebar::new();
    side.set_stack(&pages);
    side.set_width_request(182);
    let content=Row::new(Horizontal,0);
    content.append(&side);content.append(&pages);
    dialog.set_child(Some(&content));
    dialog.present();
}

fn updates(win:&ApplicationWindow) {
    win.set_default_size(565,350);
    let col=Row::new(Vertical,14);
    col.add_css_class("options");
    let title=label("CrabOS 1.2 · Software Update");
    title.add_css_class("title-strip");
    col.append(&title);
    let status=label("Checking for updates…");
    status.set_wrap(true);
    status.set_selectable(true);
    col.append(&status);
    for (name,mode) in [("Check again","check"),("Install system updates","install"),("Update Flatpak apps","flatpak")] {
        let button=Button::with_label(name);
        if mode=="install"{button.add_css_class("current");}
        let msg=status.clone();
        let container=col.downgrade();
        button.connect_clicked(move |_| {
            let Some(view)=container.upgrade() else{return};
            view.set_sensitive(false);
            msg.set_text("Working… Keep this window open.");
            let text=msg.clone();
            glib::MainContext::default().spawn_local(async move{
                let args:Vec<&str>=match mode {
                    "install"=>vec!["pkexec","/usr/lib/crabos/update","install"],
                    "flatpak"=>vec!["flatpak","update","--system","--noninteractive"],
                    _=>vec!["/usr/lib/crabos/update","check"]
                };
                let cmd:Vec<_>=args.iter().map(std::ffi::OsStr::new).collect();
                match gio::Subprocess::newv(&cmd,gio::SubprocessFlags::STDOUT_PIPE|gio::SubprocessFlags::STDERR_MERGE){
                    Ok(p)=>{
                        let result=p.communicate_utf8_future(None).await;
                        let out=result.ok().and_then(|v|v.0).unwrap_or_default();
                        let lines=out.lines().rev().take(5).collect::<Vec<_>>().into_iter().rev().collect::<Vec<_>>().join("\n");
                        text.set_text(&format!("{}\n{}",if !p.is_successful(){"Update failed or cancelled."}else if mode=="check"{"Update status"}else{"Finished. Restart after system updates."},lines));
                    },
                    Err(e)=>text.set_text(&e.to_string())
                }
                view.set_sensitive(true);
            });
        });
        col.append(&button);
        if mode=="check"{button.emit_clicked();}
    }
    let link=gtk::LinkButton::with_label("https://github.com/rique207/CrabOS/releases","CrabOS releases");
    col.append(&link);
    win.set_child(Some(&col));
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
            ||a.id().is_some_and(|id|id.trim_end_matches(".desktop").to_lowercase().contains(&q))).collect();
        hits.sort_by_key(|a|!a.display_name().to_lowercase().starts_with(&q));
        for app in hits.iter().take(6){
            let row=Row::new(Horizontal,15);
            if let Some(i)=app.icon(){
                let image=gtk::Image::from_gicon(&i);
                let id=app.id().unwrap_or_default();
                let key=match id.trim_end_matches(".desktop"){
                    "org.crabos.Files"=>"coast-files","org.crabos.Widgets"=>"preferences-desktop",
                    "org.crabos.Editor"=>"accessories-text-editor",other=>other
                };
                if !key.contains('/') && gtk::Settings::default().and_then(|s|s.gtk_icon_theme_name()).as_deref()==Some("CoastPersonal"){
                    let path=glib::user_data_dir().join("icons/CoastPersonal/scalable").join(format!("{key}.png"));
                    if path.is_file(){image.set_from_file(Some(path));}
                }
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

fn files(win:&ApplicationWindow){
    let pane=Row::new(Vertical,8);
    let list=gtk::ListBox::new();
    let path=gtk::Entry::new();
    pane.append(&path);
    let scroll=gtk::ScrolledWindow::builder().vexpand(true).child(&list).build();
    pane.append(&scroll);
    let entries=std::rc::Rc::new(std::cell::RefCell::new(Vec::new()));
    let data=entries.clone();
    let rows=list.clone();
    let status=Label::new(None);
    pane.append(&status);
    let msg=status.clone();
    path.connect_activate(move |e|{
        let root=std::path::PathBuf::from(e.text().as_str());
        let Ok(dir)=std::fs::read_dir(&root) else{msg.set_text("Cannot open this folder");return};
        while let Some(c)=rows.first_child(){rows.remove(&c);}
        let mut paths=data.borrow_mut(); paths.clear();
        paths.extend(dir.flatten().map(|d|d.path()).filter(|p|!p.file_name().unwrap().to_string_lossy().starts_with('.')));
        paths.sort_by_key(|p|(!p.is_dir(),p.clone()));
        msg.set_text(&format!("{} items",paths.len()));
        if let Some(parent)=root.parent(){paths.insert(0,parent.to_path_buf());}
        for p in paths.iter(){
            let row=Row::new(Horizontal,12);
            row.append(&icon(if p.is_dir(){"folder"}else{"text-x-generic"},25));
            row.append(&label(if Some(p.as_path())==root.parent(){".."}else{p.file_name().and_then(|n|n.to_str()).unwrap_or("File")}));
            rows.append(&row);
        }
    });
    let field=path.clone();
    list.connect_row_activated(move |_,row|{
        let p=entries.borrow()[row.index() as usize].clone();
        if p.is_dir(){field.set_text(&p.to_string_lossy());field.emit_activate();}
        else if let Err(e)=gio::AppInfo::launch_default_for_uri(&gio::File::for_path(p).uri(),None::<&gio::AppLaunchContext>){status.set_text(&e.to_string());}
    });
    path.set_text(&glib::home_dir().to_string_lossy());
    path.emit_activate();
    win.set_child(Some(&pane));
}
fn editor(win:&ApplicationWindow){
    let pane=Row::new(Vertical,8);
    let view=gtk::TextView::new();
    let buffer=view.buffer();
    let tools=Row::new(Horizontal,8);
    let status=label("New document");
    for save in [false,true]{
        let b=Button::with_label(if save{"Save As"}else{"Open"});
        let parent=win.downgrade();
        let buf=buffer.clone();
        let msg=status.clone();
        b.connect_clicked(move |_|{
            let Some(parent)=parent.upgrade() else{return};
            let dialog=gtk::FileChooserNative::new(None,Some(&parent),if save{gtk::FileChooserAction::Save}else{gtk::FileChooserAction::Open},None,None);
            let buf=buf.clone();let msg=msg.clone();
            dialog.connect_response(move |d,res|{
                if res!=gtk::ResponseType::Accept{return}
                if let Some(path)=d.file().and_then(|f|f.path()){
                    let result=if save {
                        let text=buf.text(&buf.start_iter(),&buf.end_iter(),true);
                        gio::File::for_path(&path).replace_contents(text.as_bytes(),None,false,gio::FileCreateFlags::NONE,gio::Cancellable::NONE).map(|_|()).map_err(|e|e.to_string())
                    }else if buf.is_modified(){Err("Save the current document first".into())}
                    else{std::fs::read_to_string(&path).map(|s|buf.set_text(&s)).map_err(|e|e.to_string())};
                    match result{Ok(())=>{buf.set_modified(false);msg.set_text(&path.to_string_lossy());},Err(e)=>msg.set_text(&e)}
                }
            });
            dialog.show();
        });
        tools.append(&b);
    }
    tools.append(&status);pane.append(&tools);
    pane.append(&gtk::ScrolledWindow::builder().vexpand(true).child(&view).build());
    win.connect_close_request(move |win|{
        if !buffer.is_modified(){return glib::Propagation::Proceed}
        let d=gtk::MessageDialog::builder().transient_for(win).modal(true).text("Discard unsaved changes?").buttons(gtk::ButtonsType::YesNo).build();
        let weak=win.downgrade();
        d.connect_response(move |d,r|{d.close();if r==gtk::ResponseType::Yes{if let Some(w)=weak.upgrade(){w.destroy();}}});
        d.present();glib::Propagation::Stop
    });
    win.set_child(Some(&pane));
}
fn main(){
    let find=std::env::args().any(|a|a=="--search");
    let check=std::env::args().any(|a|a=="--check");
    let widgets=std::env::args().any(|a|a=="--widgets");
    let mode=std::env::args().nth(1).unwrap_or_default();
    let app=Application::builder().application_id(if find{"org.crabos.Search"}else if widgets{"org.crabos.Widgets"}else if mode=="--files"{"org.crabos.Files"}else if mode=="--editor"{"org.crabos.Editor"}else{"org.crabos.Updates"}).build();
    app.connect_activate(move |app|{
        if let Some(existing)=app.active_window(){existing.present();return}
        theme::install();
        let style=gtk::CssProvider::new();
        style.load_from_data(include_str!("../glass.css"));
        gtk::style_context_add_provider_for_display(&gtk::gdk::Display::default().unwrap(),&style,800);
        let win=ApplicationWindow::builder().application(app).title(if find{"Search apps"}else{"Software Update"}).build();
        if !find{
            win.add_css_class("settings");
            let header=gtk::HeaderBar::new();
            header.set_decoration_layout(Some(":minimize,maximize,close"));
            win.set_titlebar(Some(&header));
        }
        if find{search(&win)}else{
            if widgets {desktop_options(&win);return;}
            win.set_default_size(720,480);
            match mode.as_str(){
                "--files"=>{win.set_title(Some("Files"));files(&win)},
                "--editor"=>{win.set_title(Some("Editor"));editor(&win)},
                _=>updates(&win)
            }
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
    app.run_with_args(&["crab-desktop"]);
}
