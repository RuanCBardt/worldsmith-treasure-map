// worldsmith by worldsmithh and the worldsmith contributors (GPL-3.0-or-later). See NOTICE.md.

use std::sync::{Mutex, OnceLock};
use windows_sys::Win32::Foundation::HMODULE;
use windows_sys::Win32::System::LibraryLoader::{
    GET_MODULE_HANDLE_EX_FLAG_FROM_ADDRESS, GET_MODULE_HANDLE_EX_FLAG_PIN, GetModuleHandleExW,
    GetModuleHandleW, GetProcAddress,
};

pub type Tick = unsafe extern "C" fn();
type Wait = unsafe extern "C" fn(u32);
type Register = unsafe extern "C" fn(HMODULE, extern "C" fn());

static CALLBACK: Mutex<Option<Tick>> = Mutex::new(None);
static WAIT: OnceLock<Wait> = OnceLock::new();

extern "C" fn script() {
    let Some(wait) = WAIT.get() else { return };
    loop {
        if let Ok(tick) = CALLBACK.try_lock() {
            if let Some(tick) = *tick {
                unsafe { tick() };
            }
        }
        unsafe { wait(0) };
    }
}

pub fn connect() -> bool {
    if WAIT.get().is_some() {
        return true;
    }
    let name: Vec<u16> = "ViceHook.dll\0".encode_utf16().collect();
    let hook = unsafe { GetModuleHandleW(name.as_ptr()) };
    if hook.is_null() {
        return false;
    }
    let (Some(register), Some(wait)) = (
        unsafe { GetProcAddress(hook, c"scriptRegister".as_ptr().cast()) },
        unsafe { GetProcAddress(hook, c"scriptWait".as_ptr().cast()) },
    ) else {
        return false;
    };
    let mut owner = std::ptr::null_mut();
    // The fiber belongs to the loader and survives a core reload. Its callback is
    // cleared under the same lock before the old core can be unloaded.
    if unsafe {
        GetModuleHandleExW(
            GET_MODULE_HANDLE_EX_FLAG_FROM_ADDRESS | GET_MODULE_HANDLE_EX_FLAG_PIN,
            script as *const u16,
            &mut owner,
        )
    } == 0
    {
        return false;
    }
    let register: Register = unsafe { std::mem::transmute(register) };
    let wait: Wait = unsafe { std::mem::transmute(wait) };
    let _ = WAIT.set(wait);
    unsafe { register(owner, script) };
    true
}

pub fn set_callback(callback: Option<Tick>) {
    *CALLBACK.lock().unwrap() = callback;
}
