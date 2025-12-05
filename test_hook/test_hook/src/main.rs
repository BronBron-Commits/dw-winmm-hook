use windows_sys::Win32::Networking::WinInet::*;
use std::ffi::CString;
use std::ptr;

fn main() {
    unsafe {
        let agent = CString::new("Tester").unwrap();
        let url = CString::new("http://example.com/test_asset.rwx").unwrap();

        let h_inet = InternetOpenA(
            agent.as_ptr() as *const u8,      // cast i8 → u8
            INTERNET_OPEN_TYPE_PRECONFIG,
            ptr::null(),
            ptr::null(),
            0,
        );

        if h_inet == ptr::null_mut() {
            eprintln!("InternetOpenA failed");
            return;
        }

        let h = InternetOpenUrlA(
            h_inet,
            url.as_ptr() as *const u8,        // cast i8 → u8
            ptr::null(),
            0,
            INTERNET_FLAG_RELOAD,
            0,
        );

        if h == ptr::null_mut() {
            eprintln!("Hook test: InternetOpenUrlA returned NULL");
        } else {
            println!("Hook test: URL opened successfully.");
        }
    }
}
