use std::{env,fs,io,path::{Path,PathBuf},process::Command};

fn phase(h:u8)->&'static str {
    match h {5..=10=>"dawn",11..=16=>"day",17..=19=>"sunset",_=>"night"}
}
fn version(s:&str)->Option<(u32,u32,u32)> {
    let mut fields=s.trim_start_matches('v').split('.');
    let v=(fields.next()?.parse().ok()?,fields.next()?.parse().ok()?,fields.next()?.parse().ok()?);
    fields.next().is_none().then_some(v)
}
fn write(path:&Path, data:&str)->io::Result<()> {
    fs::create_dir_all(path.parent().unwrap())?;
    let tmp=path.with_extension(format!("tmp-{}",std::process::id()));
    fs::write(&tmp,data)?;
    fs::rename(tmp,path)
}
fn cmd(bin:&str,args:&[&str])->io::Result<String>{
    let out=Command::new(bin).args(args).output()?;
    if !out.status.success(){return Err(io::Error::other(format!("{bin} failed")))}
    Ok(String::from_utf8_lossy(&out.stdout).trim().to_owned())
}
fn update(dir:&Path)->io::Result<()> {
    if cmd("nmcli",&["-t","-f","GENERAL.METERED","device","show"]).unwrap_or_default().contains(":yes"){return Ok(())}
    let body=cmd("curl",&["--fail","--silent","--max-filesize","65536","--max-time","20","https://raw.githubusercontent.com/rique207/CrabOS/main/updates/cosmic.txt"])?;
    let Some((tag,notes))=body.split_once('\n') else{return Ok(())};
    let Some(v)=version(tag) else{return Ok(())};
    let last=dir.join("last-notice");
    if v<=(2,0,0)||fs::read_to_string(&last).ok().and_then(|s|version(&s)).is_some_and(|old|old>=v){return Ok(())}
    let text:String=notes.chars().filter(|c|!c.is_control()&&!matches!(c,'<'|'>'|'&')).take(320).collect();
    cmd("notify-send",&["-a","CrabOS","-i","software-update-available","--",&format!("CrabOS {tag}"),&format!("{text}\nOpen System Updates to review.")])?;
    write(&last,tag)
}
fn wallpaper(config:&Path,choice:Option<String>)->io::Result<()> {
    let path=config.join("crabos/landscape");
    let explicit=choice.is_some();
    let pack=choice.or_else(||fs::read_to_string(&path).ok()).unwrap_or_default();
    if pack=="off" {return write(&path,"off")}
    if !matches!(pack.as_str(),"Lake"|"Pacific"|"Dunes"){return Ok(())}
    let hour=cmd("date",&["+%H"])?.parse::<u8>().map_err(io::Error::other)?;
    let source=format!("/usr/share/backgrounds/CrabOS/{pack}-{}.png",phase(hour));
    if !Path::new(&source).is_file(){return Err(io::Error::other("Missing background"))}
    for theme in ["",".Dark",".Light"] {
        let p=config.join(format!("cosmic/com.system76.CosmicBackground{theme}/v1/all"));
        let previous=fs::read_to_string(&p).unwrap_or_default();
        if !explicit && !previous.is_empty() && !previous.contains("/backgrounds/CrabOS/"){continue}
        if previous.contains(&source){continue}
        let template=fs::read_to_string("/usr/share/crabos/background.ron")?;
        write(&p,&template.replace("@FILE@",&source))?;
    }
    write(&path,&pack)
}
fn main()->io::Result<()>{
    let home=PathBuf::from(env::var_os("HOME").ok_or(io::ErrorKind::NotFound)?);
    let config=env::var_os("XDG_CONFIG_HOME").map(PathBuf::from).unwrap_or(home.join(".config"));
    match env::args().nth(1).as_deref(){
        Some("check")=>update(&config.join("crabos")),
        Some("wallpaper")=>wallpaper(&config,env::args().nth(2)),
        _=>Err(io::Error::other("Expected check or wallpaper"))
    }
}
#[test]
fn hours(){for (h,p) in [(0,"night"),(4,"night"),(5,"dawn"),(10,"dawn"),(11,"day"),(16,"day"),(17,"sunset"),(19,"sunset"),(20,"night"),(23,"night")]{assert_eq!(phase(h),p)}}
#[test]
fn versions(){assert!(version("v2.10.0")>version("2.9.9"));for s in ["2.0","2.1.0-rc","2.1.0.4","../a"]{assert_eq!(version(s),None)}}
