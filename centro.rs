use std::{ffi::{CString,c_char,c_void},process::Command,path::Path};
type P=*mut c_void;
type S=*const c_char;
extern "C" {
 fn gtk_init(a:P,b:P);fn gtk_main(); fn gtk_main_quit();
 fn gtk_window_new(t:i32)->P;fn gtk_window_set_title(w:P,t:S);fn gtk_window_set_position(w:P,p:i32);
 fn gtk_window_set_icon_from_file(w:P,f:S,e:P)->i32;
 fn gtk_box_new(o:i32,s:i32)->P;fn gtk_box_pack_start(b:P,w:P,ex:i32,fill:i32,pad:u32);
 fn gtk_container_add(b:P,w:P);fn gtk_container_set_border_width(b:P,v:u32);
 fn gtk_label_new(s:S)->P;fn gtk_label_set_text(w:P,s:S);fn gtk_label_set_xalign(w:P,x:f32);
 fn gtk_image_new_from_file(s:S)->P;fn gtk_button_new_with_label(s:S)->P;
 fn gtk_stack_new()->P;fn gtk_stack_add_named(w:P,c:P,s:S);fn gtk_stack_set_visible_child_name(w:P,s:S);
 fn gtk_stack_set_transition_type(w:P,t:i32);fn gtk_stack_set_transition_duration(w:P,t:u32);
 fn gtk_widget_set_name(w:P,s:S);fn gtk_widget_show_all(w:P);fn gtk_widget_set_size_request(w:P,x:i32,y:i32);
 fn gtk_css_provider_new()->P;fn gtk_css_provider_load_from_data(w:P,d:S,l:isize,e:P)->i32;
 fn gtk_style_context_add_provider_for_screen(s:P,w:P,p:u32);fn gdk_screen_get_default()->P;
 fn g_signal_connect_data(w:P,s:S,cb:P,d:P,f:P,t:i32)->u64;
}
const NIL:P=std::ptr::null_mut();
fn c(s:&str)->CString{CString::new(s).unwrap()}
static mut STACK:P=NIL;
static mut STATUS:P=NIL;
unsafe fn add(b:P,w:P){gtk_box_pack_start(b,w,0,1,0)}
unsafe fn tag(w:P,n:&str){gtk_widget_set_name(w,c(n).as_ptr())}
unsafe fn label(b:P,s:&str,n:&str)->P{let w=gtk_label_new(c(s).as_ptr());tag(w,n);gtk_label_set_xalign(w,0.);add(b,w);w}
unsafe extern "C" fn click(_:P,data:P){
 let a=*(data as *const &'static str);
 if let Some(page)=a.strip_prefix('@'){gtk_stack_set_visible_child_name(STACK,c(page).as_ptr());gtk_label_set_text(STATUS,c("").as_ptr());return}
 let mut args=a.split_whitespace();let mut cmd=Command::new(args.next().unwrap());cmd.args(args);
 let msg=if a.starts_with("pkexec /usr/local")||a.starts_with("powerprofilesctl")||a.starts_with("crabos-layout"){
 match cmd.output(){Ok(o) if o.status.success()=> "Preferência aplicada.",_=>"Ação cancelada ou indisponível neste equipamento."}
 }else if cmd.spawn().is_ok(){""}else{"Não foi possível iniciar a aplicação."};
 gtk_label_set_text(STATUS,c(msg).as_ptr())
}
unsafe fn button(b:P,s:&str,a:&'static str,n:&str){
 let w=gtk_button_new_with_label(c(s).as_ptr());tag(w,n);add(b,w);
 g_signal_connect_data(w,c("clicked").as_ptr(),click as P,Box::into_raw(Box::new(a)) as P,NIL,0);
}
unsafe fn page(id:&str,title:&str,sub:&str)->P{
 let b=gtk_box_new(1,11);gtk_container_set_border_width(b,27);gtk_stack_add_named(STACK,b,c(id).as_ptr());
 label(b,title,"title");label(b,sub,"desc");b
}
fn main(){unsafe{
 gtk_init(NIL,NIL);let w=gtk_window_new(0);gtk_window_set_position(w,1);
 gtk_window_set_title(w,c("CrabOS  ·  Centro").as_ptr());
 let logo=c("/usr/share/crabos/crabos.png");gtk_window_set_icon_from_file(w,logo.as_ptr(),NIL);
 let css=gtk_css_provider_new();gtk_css_provider_load_from_data(css,c(include_str!("style.css")).as_ptr(),-1,NIL);
 gtk_style_context_add_provider_for_screen(gdk_screen_get_default(),css,800);
 let root=gtk_box_new(0,0);gtk_container_add(w,root);
 let side=gtk_box_new(1,5);tag(side,"side");gtk_container_set_border_width(side,15);add(root,side);
 let img=gtk_image_new_from_file(c("/usr/share/crabos/small.png").as_ptr());add(side,img);
 for (t,a) in [("Início","@home"),("Ambiente","@design"),("Energia","@power"),("Aplicações","@apps"),("Atualizações","@update")]{button(side,t,a,"nav")}
 let col=gtk_box_new(1,0);gtk_box_pack_start(root,col,1,1,0);STACK=gtk_stack_new();gtk_stack_set_transition_type(STACK,1);gtk_stack_set_transition_duration(STACK,195);gtk_widget_set_size_request(STACK,465,337);gtk_box_pack_start(col,STACK,1,1,0);
 let live=Path::new("/run/live/medium/live/filesystem.squashfs").exists();
 let b=page("home","Bem-vindo ao CrabOS",if live{"Estás numa sessão de teste. Podes explorar o sistema\nantes de escolher onde o instalar."}else{"Personaliza o teu computador e gere as aplicações."});
 if live {button(b,"Instalar o CrabOS…","calamares-install-debian","primary");label(b,"Faz uma cópia dos ficheiros importantes antes de instalar.\nAs alterações da sessão de teste perdem-se ao reiniciar.","note");}
 button(b,"Explorar os ficheiros","thunar","row");button(b,"Abrir as definições","xfce4-settings-manager","row");
 let b=page("design","O teu ambiente","Escolhe a disposição da barra inferior.");
 button(b,"Barra completa  ·  menu e janelas","crabos-layout bar","row");button(b,"Dock compacto  ·  centrado","crabos-layout dock","row");button(b,"Temas, ícones e tipos de letra","xfce4-appearance-settings","row");button(b,"Fundo do ambiente de trabalho","xfdesktop-settings","row");
 let b=page("power","Energia","Os perfis dependem do suporte do equipamento.");
 for (t,a) in [("Eco  ·  poupar bateria","powerprofilesctl set power-saver"),("Equilibrado  ·  dia a dia","powerprofilesctl set balanced"),("Gaming  ·  desempenho","powerprofilesctl set performance"),("Ecrã e suspensão","xfce4-power-manager-settings")]{button(b,t,a,"row")}
 let b=page("apps","Aplicações","Pesquisa pacotes Linux por nome ou categoria.");
 button(b,"Catálogo de pacotes  ·  Synaptic","synaptic-pkexec","primary");button(b,"Configurar o Wine  ·  Windows 64 bits","winecfg","row");label(b,"Alguns programas Windows são incompatíveis com o Wine.\nEsta edição ainda não executa aplicações Android.","note");
 let active=std::fs::read_to_string("/etc/apt/apt.conf.d/99crabos").unwrap_or_default().contains("Unattended-Upgrade \"1\"");
 let b=page("update","Atualizações",if active{"Ao abrir o Centro, as atualizações automáticas de\nsegurança estavam ativas."}else{"Ao abrir o Centro, as atualizações automáticas de\nsegurança estavam desativadas."});
 button(b,"Ativar atualizações de segurança","pkexec /usr/local/sbin/crabos-update on","primary");button(b,"Desativar atualizações automáticas","pkexec /usr/local/sbin/crabos-update off","row");button(b,"Gerir atualizações manualmente","synaptic-pkexec","row");
 label(b,"O sistema não reinicia automaticamente.","note");
 STATUS=label(col,"","status");g_signal_connect_data(w,c("destroy").as_ptr(),gtk_main_quit as P,NIL,NIL,0);gtk_widget_show_all(w);gtk_main();
}}
