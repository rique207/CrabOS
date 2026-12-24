use std::{fs,io,os::unix::fs::symlink,path::Path,process::Command};

fn main() -> io::Result<()> {
    let tmp=Path::new("cursor-build");
    fs::create_dir(tmp)?;
    for (name,x,y,shape) in [
        ("CrabArrow",5,3,r##"<path d="M5 4 Q4.8 2.8 6.1 3.6 L25.4 18.2 Q26.7 19.5 24.9 19.7 L17.5 19.8 L21.5 27 Q22 28 20.7 28.7 L18.2 29.7 Q17.2 30 16.7 29 L12.4 21.3 L7.2 26 Q5.6 27.1 5.5 25 Z" fill="#191c24" stroke="white" stroke-width="1.85" stroke-linejoin="round"/>
<path d="M8.2 9.5 L15 14.8" stroke="#ff903f" stroke-linecap="round" stroke-width="2.4"/>"##),
        ("CrabDot",16,16,r##"<circle cx="16" cy="16" r="7.5" fill="#151923" stroke="white" stroke-width="2"/><circle cx="16" cy="16" r="4.3" fill="#ff8b38"/>"##)
    ]{
        let dir=Path::new("fs/usr/share/icons").join(name);
        let curs=dir.join("cursors");
        fs::create_dir_all(&curs)?;
        fs::write(dir.join("index.theme"),format!("[Icon Theme]\nName={name}\nInherits=Adwaita\n"))?;
        let svg=tmp.join("cursor.svg");
        fs::write(&svg,format!(r#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 32 32">{shape}</svg>"#))?;
        let mut config=String::new();
        for n in [24,28,32,40,48,64,80,96,128] {
            let png=tmp.join(format!("{n}.png"));
            let size=n.to_string();
            assert!(Command::new("rsvg-convert").args(["-w",&size,"-h",&size,"-o"]).arg(&png).arg(&svg).status()?.success());
            config.push_str(&format!("{n} {} {} {}\n",(x*n+16)/32,(y*n+16)/32,png.display()));
        }
        let cfg=tmp.join("cursor.conf");
        fs::write(&cfg,config)?;
        assert!(Command::new("xcursorgen").arg(cfg).arg(curs.join("left_ptr")).status()?.success());
        for alias in ["default","arrow","top_left_arrow","left-arrow","right_ptr"]{
            symlink("left_ptr",curs.join(alias))?;
        }
    }
    fs::remove_dir_all(tmp)
}
