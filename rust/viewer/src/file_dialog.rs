//! Native file selection. Filters describe the formats supported by the Rust reader.
use std::{
    io,
    path::{Path, PathBuf},
    sync::Mutex,
};

static LAST_DIRECTORY: Mutex<Option<PathBuf>> = Mutex::new(None);

pub fn open_map() -> io::Result<Option<PathBuf>> {
    choose(false, None, "Cartes EDM et MAP", "*.edm;*.map")
}

pub fn save_map(path: &Path) -> io::Result<Option<PathBuf>> {
    let (label, filter) = match path.extension().and_then(|ext| ext.to_str()) {
        Some("edm") => ("Carte EDM", "*.edm"),
        _ => ("Carte MAP", "*.map"),
    };
    choose(true, Some(path), label, filter)
}

pub fn save_png(path: &Path) -> io::Result<Option<PathBuf>> {
    choose(true, Some(path), "Image PNG", "*.png")
}

fn choose(
    save: bool,
    target: Option<&Path>,
    label: &str,
    filter: &str,
) -> io::Result<Option<PathBuf>> {
    let directory = LAST_DIRECTORY
        .lock()
        .unwrap()
        .clone()
        .or_else(|| {
            crate::appearance::read_ui_text("last-directory")
                .map(PathBuf::from)
                .filter(|p| p.is_dir())
        })
        .or_else(|| {
            target
                .and_then(Path::parent)
                .filter(|p| p.is_dir())
                .map(Path::to_owned)
        });
    let result = platform_choose(
        save,
        target.and_then(Path::file_name),
        directory.as_deref(),
        label,
        filter,
    )?;
    let result = result.map(|path| {
        if save && path.extension().is_none() {
            path.with_extension(filter.strip_prefix("*.").unwrap_or_default())
        } else {
            path
        }
    });
    if let Some(path) = &result {
        *LAST_DIRECTORY.lock().unwrap() = path.parent().map(Path::to_owned);
        if let Some(parent) = path.parent() {
            crate::appearance::write_ui_text("last-directory", &parent.to_string_lossy());
        }
    }
    Ok(result)
}

#[cfg(windows)]
fn platform_choose(
    save: bool,
    name: Option<&std::ffi::OsStr>,
    directory: Option<&Path>,
    label: &str,
    filter: &str,
) -> io::Result<Option<PathBuf>> {
    use std::{
        ffi::{c_void, OsString},
        os::windows::ffi::{OsStrExt, OsStringExt},
        ptr,
    };
    #[repr(C)]
    struct OpenFileName {
        size: u32,
        owner: *mut c_void,
        instance: *mut c_void,
        filter: *const u16,
        custom_filter: *mut u16,
        max_custom_filter: u32,
        filter_index: u32,
        file: *mut u16,
        max_file: u32,
        file_title: *mut u16,
        max_file_title: u32,
        initial_dir: *const u16,
        title: *const u16,
        flags: u32,
        file_offset: u16,
        file_extension: u16,
        default_ext: *const u16,
        custom_data: isize,
        hook: *mut c_void,
        template_name: *const u16,
        reserved: *mut c_void,
        reserved_u32: u32,
        flags_ex: u32,
    }
    #[link(name = "comdlg32")]
    extern "system" {
        fn GetOpenFileNameW(value: *mut OpenFileName) -> i32;
        fn GetSaveFileNameW(value: *mut OpenFileName) -> i32;
        fn CommDlgExtendedError() -> u32;
    }
    #[link(name = "user32")]
    extern "system" {
        fn GetActiveWindow() -> *mut c_void;
    }
    let wide = |value: &std::ffi::OsStr| value.encode_wide().chain([0]).collect::<Vec<_>>();
    let filter_text = format!("{label}\0{filter}\0\0")
        .encode_utf16()
        .collect::<Vec<_>>();
    let initial = directory.map(|p| wide(p.as_os_str()));
    let mut file = vec![0u16; 32768];
    if let Some(name) = name {
        let name = wide(name);
        if name.len() >= file.len() {
            return Err(io::Error::other("Nom de fichier trop long"));
        }
        file[..name.len()].copy_from_slice(&name);
    }
    let ext = filter
        .strip_prefix("*.")
        .filter(|s| !s.contains(';'))
        .map(|s| wide(s.as_ref()));
    let mut dialog: OpenFileName = unsafe { std::mem::zeroed() };
    dialog.size = std::mem::size_of::<OpenFileName>() as u32;
    dialog.owner = unsafe { GetActiveWindow() };
    dialog.filter = filter_text.as_ptr();
    dialog.filter_index = 1;
    dialog.file = file.as_mut_ptr();
    dialog.max_file = file.len() as u32;
    dialog.initial_dir = initial.as_ref().map_or(ptr::null(), |s| s.as_ptr());
    dialog.default_ext = ext.as_ref().map_or(ptr::null(), |s| s.as_ptr());
    // Explorer style, no current-directory change, valid path, no read-only checkbox.
    dialog.flags = 0x0008_0000
        | 0x0000_0008
        | 0x0000_0800
        | 0x0000_0004
        | if save { 0x0000_0002 } else { 0x0000_1000 };
    let ok = unsafe {
        if save {
            GetSaveFileNameW(&mut dialog)
        } else {
            GetOpenFileNameW(&mut dialog)
        }
    };
    if ok == 0 {
        let error = unsafe { CommDlgExtendedError() };
        return if error == 0 {
            Ok(None)
        } else {
            Err(io::Error::other(format!("Dialogue Windows : {error:#x}")))
        };
    }
    let end = file.iter().position(|&ch| ch == 0).unwrap_or(file.len());
    Ok(Some(PathBuf::from(OsString::from_wide(&file[..end]))))
}

#[cfg(not(windows))]
fn platform_choose(
    save: bool,
    name: Option<&std::ffi::OsStr>,
    directory: Option<&Path>,
    label: &str,
    filter: &str,
) -> io::Result<Option<PathBuf>> {
    let mut command = std::process::Command::new("zenity");
    command.arg("--file-selection");
    if save {
        command.args(["--save", "--confirm-overwrite"]);
    }
    let pattern = filter.replace(';', " ");
    command.arg(format!("--file-filter={label} | {pattern}"));
    if let Some(directory) = directory {
        let mut initial = directory.as_os_str().to_owned();
        initial.push("/");
        if let Some(name) = name {
            initial.push(name);
        }
        command.arg("--filename").arg(initial);
    } else if let Some(name) = name {
        command.arg("--filename").arg(name);
    }
    let result = command.output()?;
    if !result.status.success() {
        return if result.status.code() == Some(1) {
            Ok(None)
        } else {
            Err(io::Error::other(
                String::from_utf8_lossy(&result.stderr).into_owned(),
            ))
        };
    }
    Ok(Some(PathBuf::from(
        String::from_utf8_lossy(&result.stdout)
            .trim_end_matches(['\r', '\n'])
            .to_owned(),
    )))
}
