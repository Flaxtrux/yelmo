use windows::Win32::System::Com::{COINIT_MULTITHREADED, CoInitializeEx, CoUninitialize};
use windows::Win32::System::WinRT::{RO_INIT_MULTITHREADED, RoInitialize, RoUninitialize};

pub struct Apartment {
    winrt: bool,
    com: bool,
}

impl Apartment {
    pub fn new() -> Self {
        let com = unsafe { CoInitializeEx(None, COINIT_MULTITHREADED) }.is_ok();
        let winrt = unsafe { RoInitialize(RO_INIT_MULTITHREADED) }.is_ok();
        Self { winrt, com }
    }
}

impl Drop for Apartment {
    fn drop(&mut self) {
        if self.winrt {
            unsafe { RoUninitialize() };
        }
        if self.com {
            unsafe { CoUninitialize() };
        }
    }
}
