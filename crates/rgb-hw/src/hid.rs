//! O pedaço que fala com o Windows: acha o aparelho USB e troca relatórios com ele.

use std::{mem, ptr};

use windows_sys::Win32::Devices::DeviceAndDriverInstallation::{
    DIGCF_DEVICEINTERFACE, DIGCF_PRESENT, HDEVINFO, SP_DEVICE_INTERFACE_DATA, SP_DEVICE_INTERFACE_DETAIL_DATA_W, SetupDiDestroyDeviceInfoList,
    SetupDiEnumDeviceInterfaces, SetupDiGetClassDevsW, SetupDiGetDeviceInterfaceDetailW,
};
use windows_sys::Win32::Devices::HumanInterfaceDevice::{
    HIDD_ATTRIBUTES, HIDP_CAPS, HidD_FreePreparsedData, HidD_GetAttributes, HidD_GetFeature, HidD_GetHidGuid, HidD_GetPreparsedData, HidD_SetFeature,
    HidP_GetCaps,
};
use windows_sys::Win32::Foundation::{CloseHandle, GENERIC_READ, GENERIC_WRITE, GetLastError, HANDLE, INVALID_HANDLE_VALUE};
use windows_sys::Win32::Storage::FileSystem::{CreateFileW, FILE_SHARE_READ, FILE_SHARE_WRITE, OPEN_EXISTING};

use crate::Error;
use crate::packet::{Packet, SIZE};

pub struct Hid(HANDLE);

// O Windows aceita o mesmo aparelho em qualquer thread; aqui ele é sempre de uma só por vez.
unsafe impl Send for Hid {}

struct List(HDEVINFO);

impl Drop for List {
    fn drop(&mut self) {
        unsafe { SetupDiDestroyDeviceInfoList(self.0) };
    }
}

impl Drop for Hid {
    fn drop(&mut self) {
        unsafe { CloseHandle(self.0) };
    }
}

impl Hid {
    /// Abre o aparelho com este fabricante, produto, uso e tamanho de relatório.
    pub fn open(vendor: u16, product: u16, page: u16, usage: u16, size: u16) -> Option<Hid> {
        unsafe {
            let mut class = mem::zeroed();
            HidD_GetHidGuid(&mut class);
            let list = List(SetupDiGetClassDevsW(&class, ptr::null(), ptr::null_mut(), DIGCF_PRESENT | DIGCF_DEVICEINTERFACE));
            for index in 0.. {
                let mut item = SP_DEVICE_INTERFACE_DATA { cbSize: size_of::<SP_DEVICE_INTERFACE_DATA>() as u32, ..mem::zeroed() };
                if SetupDiEnumDeviceInterfaces(list.0, ptr::null(), &class, index, &mut item) == 0 {
                    return None;
                }
                // u64 para o alinhamento que a estrutura pede; 2 KB sobram para o caminho.
                let mut space = [0u64; 256];
                let detail = space.as_mut_ptr().cast::<SP_DEVICE_INTERFACE_DETAIL_DATA_W>();
                (*detail).cbSize = size_of::<SP_DEVICE_INTERFACE_DETAIL_DATA_W>() as u32;
                if SetupDiGetDeviceInterfaceDetailW(list.0, &item, detail, 2048, ptr::null_mut(), ptr::null_mut()) == 0 {
                    continue;
                }
                let path = (&raw const (*detail).DevicePath).cast::<u16>();
                let share = FILE_SHARE_READ | FILE_SHARE_WRITE;
                // Sem pedir acesso: só para perguntar quem é. Teclado e mouse nunca são abertos para leitura.
                let peek = CreateFileW(path, 0, share, ptr::null(), OPEN_EXISTING, 0, ptr::null_mut());
                if peek == INVALID_HANDLE_VALUE {
                    continue;
                }
                let peek = Hid(peek);
                let mut who = HIDD_ATTRIBUTES { Size: size_of::<HIDD_ATTRIBUTES>() as u32, ..mem::zeroed() };
                if !HidD_GetAttributes(peek.0, &mut who) || (who.VendorID, who.ProductID) != (vendor, product) {
                    continue;
                }
                let mut data = mem::zeroed();
                let mut caps: HIDP_CAPS = mem::zeroed();
                if HidD_GetPreparsedData(peek.0, &mut data) {
                    HidP_GetCaps(data, &mut caps);
                    HidD_FreePreparsedData(data);
                }
                if (caps.UsagePage, caps.Usage, caps.FeatureReportByteLength) != (page, usage, size) {
                    continue;
                }
                let device = CreateFileW(path, GENERIC_READ | GENERIC_WRITE, share, ptr::null(), OPEN_EXISTING, 0, ptr::null_mut());
                return (device != INVALID_HANDLE_VALUE).then_some(Hid(device));
            }
            None
        }
    }

    pub fn send(&self, p: &Packet) -> Result<(), Error> {
        if unsafe { HidD_SetFeature(self.0, p.as_ptr().cast(), SIZE as u32) } { Ok(()) } else { Err(Error::Refused(unsafe { GetLastError() })) }
    }

    pub fn read(&self, report: u8) -> Result<Packet, Error> {
        let mut p = [0; SIZE];
        p[0] = report;
        if unsafe { HidD_GetFeature(self.0, p.as_mut_ptr().cast(), SIZE as u32) } { Ok(p) } else { Err(Error::Refused(unsafe { GetLastError() })) }
    }
}
