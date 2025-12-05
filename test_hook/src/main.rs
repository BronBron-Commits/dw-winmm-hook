use windows_sys::Win32::Networking::WinInet::*;
use std::{ffi::CString, ptr};

// WinInet's HINTERNET is a void pointer
type HINTERNET = *mut core::ffi::c_void;

fn main() {
    unsafe {
        let agent = CString::new("Tester").unwrap();
        let url   = CString::new("http://example.com/test_asset.rwx").unwrap();

        let h_inet: HINTERNET = InternetOpenA(
            agent.as_ptr() as *const u8,
            INTERNET_OPEN_TYPE_PRECONFIG,
            ptr::null(),
            ptr::null(),
            0,
        );

        if h_inet.is_null() {
            eprintln!("InternetOpenA failed");
            return;
        }

        let h: HINTERNET = InternetOpenUrlA(
            h_inet,
            url.as_ptr() as *const u8,
            ptr::null(),
            0,
            INTERNET_FLAG_RELOAD,
            0,
        );

        if h.is_null() {
            eprintln!("InternetOpenUrlA returned NULL");
        } else {
            println!("URL opened successfully.");
        }
    }
}
