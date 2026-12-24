//! Fetch only the selected icons or accept the same pinned bytes from QEMU.
use std::{env,fs,io::{self,Write},path::PathBuf,process::{Command,Stdio}};

fn main() -> io::Result<()> {
    let guest=env::args().any(|a|a=="--guest");
    let base=if guest {PathBuf::from("/usr/share")} else {
        env::var_os("XDG_DATA_HOME").map(PathBuf::from)
            .unwrap_or_else(||PathBuf::from(env::var_os("HOME").unwrap()).join(".local/share"))
    };
    let folder=base.join(if guest{"icons/CoastLocal"}else{"icons/CoastPersonal"});
    let mut files=Vec::new();
    for line in include_str!("../../icons.list").lines() {
        let fields:Vec<_>=line.split_whitespace().collect();
        let (name,hash,url)=(fields[0],fields[1],fields[2]);
        let data=if guest {
            fs::read(format!("/sys/firmware/qemu_fw_cfg/by_name/opt/coast/{name}/raw"))?
        }else{
            let out=Command::new("curl").args(["--proto","=https","-fsS","--max-filesize","1048576","--max-time","15",url]).output()?;
            if !out.status.success(){return Err(io::Error::other(format!("Cannot download {name}")))}
            out.stdout
        };
        let mut check=Command::new("sha256sum").stdin(Stdio::piped()).stdout(Stdio::piped()).spawn()?;
        check.stdin.take().unwrap().write_all(&data)?;
        let result=check.wait_with_output()?;
        if !result.status.success() || !result.stdout.starts_with(hash.as_bytes()){
            return Err(io::Error::other(format!("Checksum mismatch: {name}")));
        }
        files.push((name,data));
    }
    fs::create_dir_all(folder.join("scalable"))?;
    for (name,data) in files {
        fs::write(folder.join("scalable").join(format!("{name}.png")),data)?;
    }
    fs::write(folder.join("index.theme"),include_str!("../../index.theme"))?;
    if !guest {
        let status=Command::new("gsettings").args(["set","org.gnome.desktop.interface","icon-theme","CoastPersonal"]).status()?;
        if !status.success(){return Err(io::Error::other("Cannot select theme"))}
    }
    Ok(())
}
