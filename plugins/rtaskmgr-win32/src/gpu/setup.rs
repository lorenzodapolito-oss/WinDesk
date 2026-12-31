//! The present devices of a setup class and where they sit on the PCI bus, read through SetupAPI.
use std::ptr::{null, null_mut};

/// Расположение устройства по описанию: «PCI-шина N, устройство D, функция F» (имя, адрес, текст).
pub(super) type Device = (String, (u32, u32, u32), String);

pub(super) fn locations() -> Vec<Device> {
    devices(winapi::shared::guiddef::GUID { Data1: 0x4d36e968, Data2: 0xe325, Data3: 0x11ce, Data4: [0xbf, 0xc1, 0x08, 0x00, 0x2b, 0xe1, 0x03, 0x18] })
}

/// A device's (bus, device, function) as D3DKMT reports it. An ACPI device (the NPU of a Snapdragon PC) has a bus number
/// but no address: the kernel gives 0xFFFF for its device and function.
pub(super) fn bus_address(bus: u32, address: Option<u32>) -> (u32, u32, u32) {
    let a = address.unwrap_or(u32::MAX);
    (bus, a >> 16, a & 0xFFFF)
}

/// The present devices of a setup class that have a bus number. The location text is empty for one without an address.
pub(super) fn devices(class: winapi::shared::guiddef::GUID) -> Vec<Device> {
    use winapi::um::setupapi::*;
    let mut out = vec![];
    unsafe {
        let set = SetupDiGetClassDevsW(&class, null(), null_mut(), DIGCF_PRESENT);
        if set as isize == -1 {
            return out;
        }
        let mut i = 0;
        loop {
            let mut dev: SP_DEVINFO_DATA = std::mem::zeroed();
            dev.cbSize = std::mem::size_of::<SP_DEVINFO_DATA>() as u32;
            if SetupDiEnumDeviceInfo(set, i, &mut dev) == 0 {
                break;
            }
            i += 1;
            let mut prop = |code: u32, buf: &mut [u8]| -> bool {
                let (mut ty, mut need) = (0u32, 0u32);
                SetupDiGetDeviceRegistryPropertyW(set, &mut dev, code, &mut ty, buf.as_mut_ptr(), buf.len() as u32, &mut need) != 0
            };
            let mut desc = [0u8; 512];
            let (mut bus, mut addr) = ([0u8; 4], [0u8; 4]);
            if prop(SPDRP_DEVICEDESC, &mut desc) && prop(SPDRP_BUSNUMBER, &mut bus) {
                let address = prop(SPDRP_ADDRESS, &mut addr).then(|| u32::from_le_bytes(addr));
                let w: Vec<u16> = desc.as_chunks::<2>().0.iter().map(|c| u16::from_le_bytes([c[0], c[1]])).take_while(|&c| c != 0).collect();
                let at = bus_address(u32::from_le_bytes(bus), address);
                let (b, a) = (at.0, address.unwrap_or(0));
                let location = address.map(|_| tf!("PCI-шина {b}, устройство {}, функция {}", "PCI bus {b}, device {}, function {}", it: "Bus PCI {b}, dispositivo {}, funzione {}", ar: "ناقل PCI {b}، الجهاز {}، الوظيفة {}", ja: "PCI バス {b}、デバイス {}、機能 {}", pt: "Barramento PCI {b}, dispositivo {}, função {}", zh: "PCI 总线 {b}，设备 {}，功能 {}", es: "Bus PCI {b}, dispositivo {}, función {}", de: "PCI-Bus {b}, Gerät {}, Funktion {}", fr: "Bus PCI {b}, périphérique {}, fonction {}", tr: "PCI veri yolu {b}, aygıt {}, işlev {}", tw: "PCI 匯流排 {b}、裝置 {}、函式 {}", uk: "PCI-шина {b}, пристрій {}, функція {}", (a >> 16) & 0xFFFF, a & 0xFFFF));
                out.push((String::from_utf16_lossy(&w), at, location.unwrap_or_default()));
            }
        }
        SetupDiDestroyDeviceInfoList(set);
    }
    out
}
