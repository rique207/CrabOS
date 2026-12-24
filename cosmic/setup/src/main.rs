use gtk::{gio,glib,prelude::*,Application,ApplicationWindow,Box,Button,Label,Orientation::Vertical};
use std::{path::Path,fs};
fn launch(args:&[&str])->Result<gio::Subprocess,glib::Error>{
    gio::Subprocess::newv(&args.iter().map(std::ffi::OsStr::new).collect::<Vec<_>>(),gio::SubprocessFlags::NONE)
}
fn decorate(button:&Button,icon:&str,title:&str,description:&str){
    let row=Box::new(gtk::Orientation::Horizontal,14);
    let image=gtk::Image::from_file(format!("/usr/share/icons/hicolor/scalable/actions/crab-{icon}.png"));
    image.set_pixel_size(24);
    row.append(&image);
    let text=Box::new(Vertical,3);
    text.set_hexpand(true);
    let name=Label::new(Some(title));name.set_xalign(0.);name.add_css_class("strong");text.append(&name);
    let note=Label::new(Some(description));note.set_xalign(0.);note.set_wrap(true);note.add_css_class("muted");text.append(&note);
    row.append(&text);
    let arrow=gtk::Image::from_file("/usr/share/icons/hicolor/scalable/actions/crab-next.png");arrow.set_pixel_size(18);row.append(&arrow);
    button.set_child(Some(&row));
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
        ui.load_from_data("window{background:rgba(28,29,35,.96);font-size:14px;color:#fafafa;} .page{padding:30px;} .hero{font-weight:bold;font-size:26px;} .muted{color:#c3c4ca;} .strong{font-weight:bold;font-size:15px;} .muted{font-size:13px;} headerbar{color:white;background:#202127;box-shadow:none;} button{transition:background-color 130ms ease-out;padding:14px 16px;border-radius:8px;background:#303138;color:white;border:1px solid #44454a;box-shadow:none;} button:hover{background:#41424a;} button:active{background:#232329;} button:focus-visible{outline:2px solid #ff903d;} headerbar button{padding:4px;background:transparent;border:none;} button.primary{background:#ff862d;color:#18191f;font-weight:bold;} button:disabled{opacity:.55;} progressbar progress{background:#ff862d;}");
        gtk::style_context_add_provider_for_display(&gtk::gdk::Display::default().unwrap(),&ui,800);
        let win=ApplicationWindow::builder().application(app).title("CrabOS").default_width(510).build();
        let header=gtk::HeaderBar::new();
        header.set_decoration_layout(Some(":minimize,close"));
        win.set_titlebar(Some(&header));
        let col=Box::new(Vertical,12);
        col.add_css_class("page");
        let title=Label::new(Some(if live{"Welcome to CrabOS"}else{"Make it yours"}));
        title.set_xalign(0.);title.add_css_class("hero");col.append(&title);
        let info=Label::new(Some(if live{"Choose how you’d like to get started. You can install later from the app library."}else{"Choose a landscape that follows local time. You can change this later in CrabOS Setup."}));
        info.add_css_class("muted");info.set_wrap(true);info.set_xalign(0.);col.append(&info);
        let msg=Label::new(None);msg.set_visible(!live);msg.set_wrap(true);msg.set_xalign(0.);
        if live{
            let install=Button::with_label("Install CrabOS");
            decorate(&install,"download","Install CrabOS","Choose your language, keyboard and installation drive.");
            let status=msg.clone();
            install.connect_clicked(move |_|if launch(&["/usr/local/bin/crabos-install"]).is_err(){status.set_visible(true);status.set_label("Unable to start the installer.")});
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
            decorate(&art,"art","Install ArtCraft","Creative tools for images, video, audio and documents.");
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
            decorate(&compat,"windows","Set up Windows apps","Install Bottles and create a compatibility environment.");
            let m=msg.clone();
            compat.connect_clicked(move |_|{if launch(&["/usr/lib/crabos/windows","--setup"]).is_err(){m.set_label("Cannot launch Bottles setup.")}});
            col.append(&compat);
        }
        col.append(&msg);
        let close=Button::with_label(if live{"Try the desktop"}else{"Finish and open desktop"});
        if live {decorate(&close,"laptop","Try the desktop","Explore the system without writing to your disk.");}
        else {close.add_css_class("primary");}
        let marker=done.clone();let weak=win.downgrade();
        close.connect_clicked(move |_|{
            if !live {if let Some(dir)=marker.parent(){let _=fs::create_dir_all(dir);let _=fs::write(&marker,b"2");}}
            if let Some(w)=weak.upgrade(){w.close();}
        });
        col.append(&close);win.set_child(Some(&col));win.present();
    });
    app.run_with_args(&["crab-setup"]);
}
