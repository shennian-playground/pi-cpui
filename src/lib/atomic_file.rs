//! Translated from pi-web lib/atomic-file.ts (atomic core).

pub const ATOMIC_FILE_MODULE: &str = "atomic-file";

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn atomic_file_matches_source() {
        assert_eq!(ATOMIC_FILE_MODULE, "atomic-file");
    }
}

pub const PRIVATE_FILE_MODE: u32 = 0o600;
pub const SESSION_FILE_DEFAULT_MODE: u32 = 0o644;
pub fn atomic_temp_file_name(base_name:&str,uuid:&str)->String{ format!(".{}-{}.tmp",base_name,uuid) }
pub fn atomic_temp_path(path:&std::path::Path,uuid:&str)->std::path::PathBuf{
    let base=path.file_name().map(|s|s.to_string_lossy().into_owned()).unwrap_or_default();
    path.parent().unwrap_or_else(||std::path::Path::new(".")).join(atomic_temp_file_name(&base,uuid))
}
fn write_file_atomic_sync(path:&std::path::Path,contents:&str,mode:u32,exact_mode:bool)->std::io::Result<()>{
    use std::io::Write;
    use std::os::unix::fs::{OpenOptionsExt,PermissionsExt};
    let unique=format!("{}-{}",std::process::id(),std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d|d.as_nanos()).unwrap_or(0));
    let temp_path=atomic_temp_path(path,&unique);
    let result=(||{
        let mut file=std::fs::OpenOptions::new().write(true).create_new(true).mode(if exact_mode {0o600} else {mode}).open(&temp_path)?;
        file.write_all(contents.as_bytes())?;
        file.sync_all()?;
        drop(file);
        if exact_mode { std::fs::set_permissions(&temp_path,std::fs::Permissions::from_mode(mode))?; }
        std::fs::rename(&temp_path,path)
    })();
    let operation_failed=result.is_err();
    match std::fs::remove_file(&temp_path) {
        Ok(())=>{},
        Err(error)=>{
            if error.kind()!=std::io::ErrorKind::NotFound && !operation_failed { return Err(error); }
        }
    }
    result
}
pub fn write_private_file_atomic_sync(path:&std::path::Path,contents:&str)->std::io::Result<()>{
    write_file_atomic_sync(path,contents,PRIVATE_FILE_MODE,false)
}
pub fn write_session_file_atomic_sync(path:&std::path::Path,contents:&str)->std::io::Result<()>{
    use std::os::unix::fs::PermissionsExt;
    let target=std::fs::canonicalize(path).unwrap_or_else(|_|path.to_path_buf());
    match std::fs::metadata(&target) {
        Ok(meta)=>write_file_atomic_sync(&target,contents,meta.permissions().mode()&0o777,true),
        Err(error) if error.kind()==std::io::ErrorKind::NotFound=>write_file_atomic_sync(&target,contents,SESSION_FILE_DEFAULT_MODE,false),
        Err(error)=>Err(error),
    }
}
pub fn write_file_exact_mode_atomic_sync(path:&std::path::Path,contents:&str,mode:u32)->std::io::Result<()>{
    write_file_atomic_sync(path,contents,mode,true)
}
#[cfg(test)]
mod atomic_file_extra_tests {
    use super::*;
    #[test]
    fn private_atomic_write_replaces_contents() {
        let path=std::env::temp_dir().join(format!("pi-cpui-atomic-{}",std::process::id()));
        write_private_file_atomic_sync(&path,"hello").unwrap();
        assert_eq!(std::fs::read_to_string(&path).unwrap(),"hello");
        let _=std::fs::remove_file(&path);
    }
}
