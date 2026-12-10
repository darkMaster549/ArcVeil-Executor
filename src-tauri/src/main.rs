use libloading::{Library, Symbol};
use once_cell::sync::OnceCell;
use std::ffi::{c_char, CString};
use tauri::{Manager, GlobalShortcutManager};
use serde::Deserialize;

static D: OnceCell<Library> = OnceCell::new();

fn l() -> &'static Library {
    D.get_or_init(|| {
        let x = unsafe { Library::new("wearedevs_exploit_api.dll").unwrap() };
        unsafe { x.get::<extern "C" fn()>(b"initialize").unwrap()() };
        x
    })
}

fn do_inject() {
    let f: Symbol<extern "C" fn()> = unsafe { l().get(b"attach").unwrap() };
    f();
}

fn do_run(s: &str) {
    let c = CString::new(s).unwrap();
    let f: Symbol<extern "C" fn(*const c_char)> = unsafe { l().get(b"execute").unwrap() };
    f(c.as_ptr());
}

#[derive(Deserialize)]
struct Arg {
    s: String,
}

fn main() {
    tauri::Builder::default()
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
        .on_page_load(|window, _| {
            let w1 = window.clone();
            let w2 = window.clone();
            w1.listen("tauri://ipc", move |event| {
                let payload = event.payload().unwrap();
                if payload.contains("\"cmd\":\"inject\"") {
                    do_inject();
                    // safe emit using the cloned window
                    let _ = w2.emit("injected", true);
                } else if payload.contains("\"cmd\":\"run\"") {
                    if let Ok(arg) = serde_json::from_str::<Arg>(payload) {
                        do_run(&arg.s);
                    }
                }
            });
        })
        .run(tauri::generate_context!())
        .expect("err");
}
