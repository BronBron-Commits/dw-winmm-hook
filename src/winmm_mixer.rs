pub type MMRESULT = u32;

#[no_mangle]
pub extern "system" fn mixerGetNumDevs() -> u32 {
    0
}

#[no_mangle]
pub extern "system" fn mixerOpen(
    _phmx: *mut usize,
    _uDeviceID: u32,
    _dwCallback: usize,
    _dwInstance: usize,
    _fdwOpen: u32,
) -> MMRESULT {
    0
}

#[no_mangle]
pub extern "system" fn mixerClose(_hmx: usize) -> MMRESULT {
    0
}

#[no_mangle]
pub extern "system" fn mixerGetDevCapsA(
    _uDeviceID: u32,
    _pmxcaps: *mut u8,
    _cbmxcaps: u32,
) -> MMRESULT {
    0
}

#[no_mangle]
pub extern "system" fn mixerGetDevCapsW(
    _uDeviceID: u32,
    _pmxcaps: *mut u8,
    _cbmxcaps: u32,
) -> MMRESULT {
    0
}

#[no_mangle]
pub extern "system" fn mixerGetLineInfoA(
    _hmxobj: usize,
    _pmxl: *mut u8,
    _fdwInfo: u32,
) -> MMRESULT {
    0
}

#[no_mangle]
pub extern "system" fn mixerGetLineInfoW(
    _hmxobj: usize,
    _pmxl: *mut u8,
    _fdwInfo: u32,
) -> MMRESULT {
    0
}

#[no_mangle]
pub extern "system" fn mixerGetLineControlsA(
    _hmxobj: usize,
    _pmxlc: *mut u8,
    _fdwInfo: u32,
) -> MMRESULT {
    0
}

#[no_mangle]
pub extern "system" fn mixerGetLineControlsW(
    _hmxobj: usize,
    _pmxlc: *mut u8,
    _fdwInfo: u32,
) -> MMRESULT {
    0
}

#[no_mangle]
pub extern "system" fn mixerGetControlDetailsA(
    _hmxobj: usize,
    _pmxcd: *mut u8,
    _fdwDetails: u32,
) -> MMRESULT {
    0
}

#[no_mangle]
pub extern "system" fn mixerGetControlDetailsW(
    _hmxobj: usize,
    _pmxcd: *mut u8,
    _fdwDetails: u32,
) -> MMRESULT {
    0
}
