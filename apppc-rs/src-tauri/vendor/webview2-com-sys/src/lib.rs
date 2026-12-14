#[allow(
    non_snake_case,
    non_upper_case_globals,
    non_camel_case_types,
    dead_code,
    clippy::all
)]
pub mod Microsoft {
    pub mod Web {
        pub mod WebView2 {
            pub mod Win32 {
                pub(crate) mod loader {
                    use std::ffi::c_void;
                    use std::sync::OnceLock;

                    static WEBVIEW2_DLL_BYTES: &[u8] =
                        include_bytes!("../x64/WebView2Loader.dll");
                    static MODULE_HANDLE: OnceLock<usize> = OnceLock::new();

                    #[link(name = "kernel32")]
                    extern "system" {
                        fn LoadLibraryW(lpLibFileName: *const u16) -> *mut c_void;
                        fn GetProcAddress(
                            hModule: *mut c_void,
                            lpProcName: *const u8,
                        ) -> *const c_void;
                    }

                    fn ensure_loaded() -> *mut c_void {
                        let addr = *MODULE_HANDLE.get_or_init(|| {
                            let target_path = std::env::temp_dir()
                                .join("NihonGO_WebView2Loader_0_39_1_x64.dll");
                            let needs_write = match std::fs::metadata(&target_path) {
                                Ok(m) => m.len() as usize != WEBVIEW2_DLL_BYTES.len(),
                                Err(_) => true,
                            };
                            if needs_write {
                                let tmp_path = std::env::temp_dir().join(format!(
                                    "NihonGO_wv2_{}.tmp",
                                    std::process::id()
                                ));
                                if std::fs::write(&tmp_path, WEBVIEW2_DLL_BYTES).is_ok() {
                                    let _ = std::fs::rename(&tmp_path, &target_path);
                                    if !target_path.exists() {
                                        let _ = std::fs::write(&target_path, WEBVIEW2_DLL_BYTES);
                                    }
                                    let _ = std::fs::remove_file(&tmp_path);
                                }
                            }
                            let mut wide: Vec<u16> = target_path
                                .as_os_str()
                                .to_string_lossy()
                                .encode_utf16()
                                .collect();
                            wide.push(0);
                            let h = unsafe { LoadLibraryW(wide.as_ptr()) };
                            h as usize
                        });
                        addr as *mut c_void
                    }

                    pub unsafe fn get_proc(name_nul: &[u8]) -> Option<*const c_void> {
                        let h = ensure_loaded();
                        if h.is_null() {
                            return None;
                        }
                        let p = GetProcAddress(h, name_nul.as_ptr());
                        if p.is_null() {
                            None
                        } else {
                            Some(p)
                        }
                    }
                }

                mod windows_core {
                    macro_rules! link_webview2 {
                        ($library:literal $abi:literal fn $name:ident ($($arg:ident : $ty:ty),* $(,)?) -> $ret:ty) => {
                            #[allow(non_snake_case)]
                            unsafe fn $name($($arg: $ty),*) -> $ret {
                                let proc_name = concat!(stringify!($name), "\0");
                                match crate::Microsoft::Web::WebView2::Win32::loader::get_proc(proc_name.as_bytes()) {
                                    Some(ptr) => {
                                        let f: unsafe extern "system" fn($($ty),*) -> $ret =
                                            core::mem::transmute(ptr);
                                        f($($arg),*)
                                    }
                                    None => windows_core::HRESULT(-2147467259i32), // E_FAIL
                                }
                            }
                        };
                    }

                    pub(crate) use ::windows_core::*;
                    pub(crate) use link_webview2 as link;
                }

                include!("bindings.rs");
            }
        }
    }
}

pub mod declared_interfaces;

pub fn available_browser_version() -> Result<String, String> {
    use crate::Microsoft::Web::WebView2::Win32::GetAvailableCoreWebView2BrowserVersionString;
    let mut ver_ptr = ::windows_core::PWSTR::null();
    unsafe {
        GetAvailableCoreWebView2BrowserVersionString(::windows_core::PCWSTR::null(), &mut ver_ptr)
            .map_err(|e| format!("{:?}", e))?;
        ver_ptr.to_string().map_err(|e| format!("{:?}", e))
    }
}

