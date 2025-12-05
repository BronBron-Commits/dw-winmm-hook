use windows_sys::Win32::Networking::WinInet::*;
use std::ffi::CString;

fn main() {
    unsafe {
        let agent = CString::new("Tester").unwrap();
        let url = CString::new("http://example.com/test_asset.rwx").unwrap();

        let h_inet = InternetOpenA(
            agent.as_ptr(),
            INTERNET_OPEN_TYPE_DIRECT,
            std::ptr::null(),
            std::ptr::null(),
            0,
        );

        if h_inet == 0 {
            eprintln!("InternetOpenA failed");
            return;
        }

        let h = InternetOpenUrlA(
            h_inet,
            url.as_ptr(),
            std::ptr::null(),
            0,
            INTERNET_FLAG_RELOAD,
            0
        );

        if h == 0 {
            eprintln!("Hook test: InternetOpenUrlA returned NULL");
        } else {
            println!("Hook test: URL opened successfully.");
        }
    }
}
