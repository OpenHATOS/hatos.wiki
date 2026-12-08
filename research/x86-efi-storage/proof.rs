use std::{
    fs::{self, OpenOptions},
    io::{self, Write},
    path::Path,
};

const MARKER: &str = "x86 EFI storage marker\n";

fn main() -> io::Result<()> {
    if fs::read_to_string("/etc/storage-probe")? != "HATOS read-only root marker\n" {
        return Err(io::Error::other("wrong system root"));
    }
    let mounts = fs::read_to_string("/proc/self/mountinfo")?;
    for (target, mode) in [("/", "ro"), ("/data", "rw")] {
        let line = mounts
            .lines()
            .find(|line| {
                let mut fields = line.split_whitespace().skip(4);
                fields.next() == Some(target)
                    && fields.next().is_some_and(|flags| flags.split(',').any(|flag| flag == mode))
                    && line.contains(" - ext4 ")
            })
            .ok_or_else(|| io::Error::other(format!("missing ext4 {mode} mount at {target}")))?;
        println!("Mount proof: {line}");
    }

    let path = Path::new("/data/storage-probe");
    match OpenOptions::new().write(true).create_new(true).open(path) {
        Ok(mut file) => {
            file.write_all(MARKER.as_bytes())?;
            file.sync_all()?;
            fs::File::open("/data")?.sync_all()?;
            println!("HATOS storage probe: marker written");
        }
        Err(error) if error.kind() == io::ErrorKind::AlreadyExists => {
            if fs::read_to_string(path)? != MARKER {
                return Err(io::Error::other("persistent marker changed"));
            }
            println!("HATOS storage probe: marker survived");
        }
        Err(error) => return Err(error),
    }
    Ok(())
}
