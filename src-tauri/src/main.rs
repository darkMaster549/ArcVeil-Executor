use libloading::{Library, Symbol};
use once_cell::sync::OnceCell;
use std::ffi::{c_char, CString};
use tauri::{Manager, GlobalShortcutManager};

static D: OnceCell<Library> = OnceCell::new();

fn l() -> &'static Library {
    D.get_or_init(|| {
        let x = unsafe { Library::new("wearedevs_exploit_api.dll").unwrap() };
        unsafe { x.get::<extern "C" fn()>(b"initialize").unwrap()() };
        x
    })
}

#[tauri::command]
pub fn attach_cmd() -> bool {
    let f: Symbol<extern "C" fn()> = unsafe { l().get(b"attach").unwrap() };
    f();
    true
}

#[tauri::command]
pub fn execute_cmd(s: &str) {
    let c = CString::new(s).unwrap();
    let f: Symbol<extern "C" fn(*const c_char)> = unsafe { l().get(b"execute").unwrap() };
    f(c.as_ptr());
}

fn main() {
    tauri::Builder::default()
        .invoke_handler(tauri::generate_handler![attach_cmd, execute_cmd])
        .setup(|app| {
            let w = app.get_window("main").unwrap();
            let wc = w.clone();
            app.global_shortcut_manager()
                .register("m", move || {
                    if wc.is_visible().unwrap_or(false) { wc.hide().unwrap(); }
                    else { wc.show().unwrap(); wc.set_focus().unwrap(); }
                })
                .unwrap();
            Ok(())
        })
        .run(tauri::generate_context!())
        .expect("err");
                  }
