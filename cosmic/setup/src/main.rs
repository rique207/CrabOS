use gtk::{gio,glib,prelude::*,Application,ApplicationWindow,Box,Button,Label,Orientation::Vertical};
use std::{path::Path,fs};
fn launch(args:&[&str])->Result<gio::Subprocess,glib::Error>{
    gio::Subprocess::newv(&args.iter().map(std::ffi::OsStr::new).collect::<Vec<_>>(),gio::SubprocessFlags::NONE)
}
fn main(){
    let auto=std::env::args().any(|a|a=="--first");
    let done=glib::user_config_dir().join("crabos/setup-complete");
    let live=Path::new("/run/live/medium/live/filesystem.squashfs").exists();
    if auto && !live && done.exists(){return}
    let app=Application::builder().application_id("org.crabos.Setup").build();
    app.connect_activate(move |app|{
        if let Some(win)=app.active_window(){win.present();return}
        let ui=gtk::CssProvider::new();
        ui.load_from_data("window{background:#18191f;color:#fafafa;} .page{padding:26px;} .hero{font-weight:bold;font-size:26px;} .muted{color:#c3c4ca;} button{padding:11px 15px;border-radius:12px;background:#303138;color:white;border:1px solid #44454a;box-shadow:none;} button:hover{background:#41424a;} button.primary{background:#ff862d;color:#18191f;font-weight:bold;} button:disabled{opacity:.55;} progressbar progress{background:#ff862d;}");
        gtk::style_context_add_provider_for_display(&gtk::gdk::Display::default().unwrap(),&ui,800);
        let win=ApplicationWindow::builder().application(app).title("CrabOS").default_width(510).build();
        let col=Box::new(Vertical,12);
        col.add_css_class("page");
        let title=Label::new(Some(if live{"Welcome to CrabOS"}else{"Make it yours"}));
        title.set_xalign(0.);title.add_css_class("hero");col.append(&title);
        let info=Label::new(Some(if live{"Try COSMIC without changing your disk, or start setup. Choose your language and keyboard before creating a local account."}else{"Choose a landscape that follows local time. You can change this later in CrabOS Setup."}));
        info.add_css_class("muted");info.set_wrap(true);info.set_xalign(0.);col.append(&info);
        let msg=Label::new(None);msg.set_wrap(true);msg.set_xalign(0.);
        if live{
            let install=Button::with_label("Install CrabOS");
            install.add_css_class("primary");
            let status=msg.clone();
            install.connect_clicked(move |_|if launch(&["/usr/local/bin/crabos-install"]).is_err(){status.set_label("Unable to start the installer.")});
            col.append(&install);
        }else{
            let choices=gtk::DropDown::from_strings(&["Keep current wallpaper","Lake","Dunes","Pacific","Stop automatic changes"]);
            choices.connect_selected_notify(move |s|{
                if let Some(choice)=["Lake","Dunes","Pacific","off"].get(s.selected().wrapping_sub(1) as usize){
                    let _=launch(&["/usr/bin/crab","wallpaper",choice]);
                }
            });
            col.append(&choices);
            let section=Label::new(Some("ArtCraft  •  19 creative apps  •  2.36 GB download"));
            section.set_xalign(0.);col.append(&section);
            let art=Button::with_label("Download and install ArtCraft");
            art.add_css_class("primary");
            let status=msg.clone();
            art.connect_clicked(move |b|{
                let button=b.clone();let status=status.clone();
                button.set_sensitive(false);status.set_label("Downloading and verifying packages. Keep this window open.");
                glib::MainContext::default().spawn_local(async move{
                    let ok=match launch(&["pkexec","/usr/lib/crabos/artcraft"]){
                        Ok(p)=>p.wait_check_future().await.is_ok(),Err(_)=>false
                    };
                    status.set_label(if ok{"ArtCraft installed. Find your apps in the library."}else{"Installation interrupted. Check your connection and free space, then retry."});
                    button.set_sensitive(!ok);
                });
            });
            col.append(&art);
            let compat=Button::with_label("Set up Windows apps with Bottles");
            let m=msg.clone();
            compat.connect_clicked(move |_|{if launch(&["/usr/lib/crabos/windows","--setup"]).is_err(){m.set_label("Cannot launch Bottles setup.")}});
            col.append(&compat);
        }
        col.append(&msg);
        let close=Button::with_label(if live{"Try the desktop"}else{"Finish and open desktop"});
        let marker=done.clone();let weak=win.downgrade();
        close.connect_clicked(move |_|{
            if !live {if let Some(dir)=marker.parent(){let _=fs::create_dir_all(dir);let _=fs::write(&marker,b"2");}}
            if let Some(w)=weak.upgrade(){w.close();}
        });
        col.append(&close);win.set_child(Some(&col));win.present();
    });
    app.run_with_args(&["crab-setup"]);
}
