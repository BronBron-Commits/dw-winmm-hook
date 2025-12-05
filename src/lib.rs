mod winmm;
mod winmm_mixer;

#[no_mangle]
pub extern "system" fn DllMain(
    _hinst: usize,
    _reason: u32,
    _reserved: *mut core::ffi::c_void,
) -> i32 {
    1
}
