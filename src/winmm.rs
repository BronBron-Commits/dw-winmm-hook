use windows_sys::Win32::System::SystemInformation::GetTickCount;

// MMRESULT is a typedef for UINT in the real Windows headers.
pub type MMRESULT = u32;

#[no_mangle]
pub extern "system" fn timeBeginPeriod(_period: u32) -> MMRESULT {
    0
}

#[no_mangle]
pub extern "system" fn timeEndPeriod(_period: u32) -> MMRESULT {
    0
}

#[no_mangle]
pub extern "system" fn timeGetTime() -> u32 {
    unsafe { GetTickCount() }
}

#[no_mangle]
pub extern "system" fn waveOutOpen(
    _phwo: *mut usize,
    _uDeviceID: u32,
    _lpFormat: *const u8,
    _dwCallback: usize,
    _dwInstance: usize,
    _fdwOpen: u32,
) -> MMRESULT {
    0
}

#[no_mangle]
pub extern "system" fn waveOutClose(_hwo: usize) -> MMRESULT {
    0
}

#[no_mangle]
pub extern "system" fn waveOutWrite(
    _hwo: usize,
    _pWaveHdr: *mut u8,
    _cbwh: u32,
) -> MMRESULT {
    0
}

#[no_mangle]
pub extern "system" fn joyGetPos(_id: u32, _pji: *mut u8) -> u32 {
    0
}

#[no_mangle]
pub extern "system" fn PlaySoundA(
    _pszSound: *const u8,
    _hmod: usize,
    _fdwSound: u32,
) -> i32 {
    1
}

#[no_mangle]
pub extern "system" fn PlaySoundW(
    _pszSound: *const u16,
    _hmod: usize,
    _fdwSound: u32,
) -> i32 {
    1
}
