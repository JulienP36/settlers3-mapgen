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

pub fn open_collection() -> io::Result<Option<PathBuf>> {
    choose(false, None, "JSON", "*.json")
}

pub fn save_collection() -> io::Result<Option<PathBuf>> {
    choose(
        true,
        Some(Path::new("MapGen_configurations.json")),
        "JSON",
        "*.json",
    )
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

/// Native directory selector for exports.
#[cfg(not(windows))]
pub fn choose_directory(initial: &Path) -> io::Result<Option<PathBuf>> {
    let mut start = initial.as_os_str().to_os_string();
    start.push("/");
    let result = std::process::Command::new("zenity")
        .args(["--file-selection", "--directory", "--filename"])
        .arg(start)
        .output()?;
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

#[cfg(windows)]
pub fn choose_directory(initial: &Path) -> io::Result<Option<PathBuf>> {
    use std::{
        ffi::{c_void, OsString},
        os::windows::ffi::{OsStrExt, OsStringExt},
        ptr,
    };
    #[repr(C)]
    struct BrowseInfo {
        owner: *mut c_void,
        root: *const c_void,
        display: *mut u16,
        title: *const u16,
        flags: u32,
        callback: Option<unsafe extern "system" fn(*mut c_void, u32, isize, isize) -> i32>,
        data: isize,
        image: i32,
    }
    #[link(name = "shell32")]
    extern "system" {
        fn SHBrowseForFolderW(info: *mut BrowseInfo) -> *mut c_void;
        fn SHGetPathFromIDListW(id: *const c_void, path: *mut u16) -> i32;
    }
    #[link(name = "ole32")]
    extern "system" {
        fn CoInitializeEx(reserved: *mut c_void, flags: u32) -> i32;
        fn CoUninitialize();
        fn CoTaskMemFree(mem: *mut c_void);
    }
    #[link(name = "user32")]
    extern "system" {
        fn GetActiveWindow() -> *mut c_void;
        fn SendMessageW(h: *mut c_void, msg: u32, w: usize, l: isize) -> isize;
    }
    unsafe extern "system" fn callback(h: *mut c_void, msg: u32, _: isize, data: isize) -> i32 {
        if msg == 1 && data != 0 {
            SendMessageW(h, 1127, 1, data);
        }
        0
    }
    let init = unsafe { CoInitializeEx(ptr::null_mut(), 2) };
    if init < 0 {
        return Err(io::Error::other(format!("Dialogue COM : {init:#x}")));
    }
    let initial: Vec<u16> = initial.as_os_str().encode_wide().chain([0]).collect();
    let title: Vec<u16> = "Dossier d’export\0".encode_utf16().collect();
    let mut display = [0u16; 260];
    let mut info = BrowseInfo {
        owner: unsafe { GetActiveWindow() },
        root: ptr::null(),
        display: display.as_mut_ptr(),
        title: title.as_ptr(),
        flags: 0x41,
        callback: Some(callback),
        data: initial.as_ptr() as isize,
        image: 0,
    };
    let id = unsafe { SHBrowseForFolderW(&mut info) };
    let result = if id.is_null() {
        Ok(None)
    } else {
        let mut path = [0u16; 260];
        let ok = unsafe { SHGetPathFromIDListW(id, path.as_mut_ptr()) };
        unsafe { CoTaskMemFree(id) };
        if ok == 0 {
            Err(io::Error::other("Dossier invalide."))
        } else {
            let end = path.iter().position(|&v| v == 0).unwrap_or(path.len());
            Ok(Some(PathBuf::from(OsString::from_wide(&path[..end]))))
        }
    };
    unsafe { CoUninitialize() };
    result
}
