use gtk::{gio,prelude::*};

pub fn install(){
    let settings=gio::Settings::new("org.gnome.desktop.interface");
    let provider=gtk::CssProvider::new();
    gtk::style_context_add_provider_for_display(&gtk::gdk::Display::default().unwrap(),&provider,810);
    let apply=move |s:&gio::Settings|{
        let color=match s.string("accent-color").as_str(){
            "blue"=>"#307bf5","green"=>"#16834f","teal"=>"#008586","red"=>"#e03442",
            "yellow"=>"#ffbc31","pink"=>"#d3428d","purple"=>"#8856de","slate"=>"#68758a",_=>"#ff7800"
        };
        let fg=if color=="#ffbc31" {"#201900"}else{"#ffffff"};
        provider.load_from_data(&format!("@define-color accent_color {color}; @define-color accent_bg_color {color}; @define-color accent_fg_color {fg}; @define-color window_bg_color #202128; @define-color headerbar_bg_color #272830;"));
        if let Some(ui)=gtk::Settings::default(){
            ui.set_gtk_application_prefer_dark_theme(true);
            ui.set_gtk_icon_theme_name(Some(&s.string("icon-theme")));
            ui.set_gtk_enable_animations(s.boolean("enable-animations"));
        }
    };
    apply(&settings);
    settings.connect_changed(None,move |s,_|apply(s));
    // Keep the GSettings subscription alive for this application.
    if let Some(app)=gio::Application::default(){app.connect_shutdown(move |_|{let _=&settings;});}
}
