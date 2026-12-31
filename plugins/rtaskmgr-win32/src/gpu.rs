//! Видеоадаптеры независимо от производителя: список через DXGI, температура через D3DKMT (так же, как у диспетчера Windows),
//! версия DirectX через D3D12 и физическое расположение через SetupAPI.
use std::ffi::c_void;
use std::ptr::null_mut;
use winapi::um::libloaderapi::{FreeLibrary, GetProcAddress, LoadLibraryExW};

pub mod filter;
mod npu;
mod setup;
pub use npu::npus;
#[cfg(test)]
use setup::bus_address;
use setup::{devices, locations, Device};

fn wide(s: &str) -> Vec<u16> {
    s.encode_utf16().chain(Some(0)).collect()
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Adapter {
    pub name: String,
    pub vendor: u32,
    pub luid: (u32, i32), // (младшая часть, старшая часть)
    pub dedicated: u64,   // байт
    pub shared: u64,
    pub dx: String,       // «DirectX 12 (FL 12.1)»
    pub location: String, // «PCI-шина 1, устройство 0, функция 0»
    pub npu: bool,        // a compute-only adapter from `npus`, not a video card
    pub software: bool,   // DXGI_ADAPTER_FLAG_SOFTWARE or DXGI_ADAPTER_FLAG_REMOTE
}

#[repr(C)]
struct Guid(u32, u16, u16, [u8; 8]);

const IID_IDXGIFACTORY1: Guid = Guid(0x770aae78, 0xf26f, 0x4dba, [0xa8, 0x29, 0x25, 0x3c, 0x83, 0xd1, 0xb3, 0x87]);
const IID_ID3D12DEVICE: Guid = Guid(0x189819f1, 0x1db6, 0x4b57, [0xbe, 0x54, 0x18, 0x21, 0x33, 0x9b, 0x85, 0xf7]);

#[link(name = "dxgi")]
unsafe extern "system" {
    fn CreateDXGIFactory1(riid: *const Guid, out: *mut *mut c_void) -> i32;
}

// The D3DKMT thunks are looked up when first needed, not linked: the GNU (mingw) import library binds them to a gdi32.dll
// that newer Windows builds do not export them from, and a missing import stops the exe before main ("entry point not found").
type OpenFn = unsafe extern "system" fn(*mut OpenFromLuid) -> i32;
type QueryFn = unsafe extern "system" fn(*mut QueryInfo) -> i32;
type CloseFn = unsafe extern "system" fn(*mut u32) -> i32;

struct Kmt {
    open: OpenFn,
    query: QueryFn,
    close: CloseFn,
}

fn kmt() -> Option<&'static Kmt> {
    static KMT: std::sync::OnceLock<Option<Kmt>> = std::sync::OnceLock::new();
    KMT.get_or_init(|| unsafe {
        for dll in ["gdi32.dll", "gdi32full.dll", "api-ms-win-dx-d3dkmt-l1-1-0.dll", "ext-ms-win-gdi-dxgkrnl-l1-1-0.dll"] {
            let lib = LoadLibraryExW(wide(dll).as_ptr(), null_mut(), 0x800); // LOAD_LIBRARY_SEARCH_SYSTEM32
            if lib.is_null() {
                continue;
            }
            let (o, q, c) = (
                GetProcAddress(lib, c"D3DKMTOpenAdapterFromLuid".as_ptr()),
                GetProcAddress(lib, c"D3DKMTQueryAdapterInfo".as_ptr()),
                GetProcAddress(lib, c"D3DKMTCloseAdapter".as_ptr()),
            );
            if !o.is_null() && !q.is_null() && !c.is_null() {
                return Some(Kmt { open: std::mem::transmute(o), query: std::mem::transmute(q), close: std::mem::transmute(c) });
            }
        }
        None
    })
    .as_ref()
}

#[repr(C)]
struct OpenFromLuid {
    low: u32,
    high: i32,
    handle: u32,
}

#[repr(C)]
struct QueryInfo {
    handle: u32,
    ty: u32,
    data: *mut c_void,
    size: u32,
}

/// Вызов метода COM-объекта по номеру в таблице виртуальных методов.
unsafe fn vtbl<T: Copy>(obj: *mut c_void, idx: usize) -> T {
    unsafe {
        let table = *(obj as *const *const usize);
        std::mem::transmute_copy(&*table.add(idx))
    }
}

unsafe fn release(obj: *mut c_void) {
    unsafe {
        let f: unsafe extern "system" fn(*mut c_void) -> u32 = vtbl(obj, 2);
        f(obj);
    }
}

/// Наивысший поддерживаемый уровень возможностей Direct3D для адаптера.
fn directx_level(adapter: *mut c_void) -> String {
    unsafe {
        let lib = LoadLibraryExW(wide("d3d12.dll").as_ptr(), null_mut(), 0x800 /* System32 only */);
        if lib.is_null() {
            return "DirectX 11".into();
        }
        let f = GetProcAddress(lib, c"D3D12CreateDevice".as_ptr());
        if f.is_null() {
            FreeLibrary(lib);
            return "DirectX 11".into();
        }
        let create: unsafe extern "system" fn(*mut c_void, i32, *const Guid, *mut *mut c_void) -> i32 = std::mem::transmute(f);
        let mut level = String::from("DirectX 11");
        for (fl, name) in [(0xC200, "12_2"), (0xC100, "12_1"), (0xC000, "12_0"), (0xB100, "11_1"), (0xB000, "11_0")] {
            // ppDevice = NULL: функция только проверяет, можно ли создать устройство (0 или 1 — можно)
            let hr = create(adapter, fl, &IID_ID3D12DEVICE, null_mut());
            if hr == 0 || hr == 1 {
                level = format!("DirectX {} (FL {name})", if fl >= 0xC000 { "12" } else { "11" });
                break;
            }
        }
        FreeLibrary(lib);
        level
    }
}

/// Температура ядра GPU, °C — через D3DKMT_ADAPTER_PERFDATA (работает у NVIDIA, AMD и Intel, если драйвер её отдаёт).
pub fn temperature(luid: (u32, i32)) -> Option<f32> {
    let k = kmt()?;
    unsafe {
        let mut open = OpenFromLuid { low: luid.0, high: luid.1, handle: 0 };
        if (k.open)(&mut open) != 0 {
            return None;
        }
        // D3DKMT_ADAPTER_PERFDATA: PhysicalAdapterIndex(4)+выравн.(4), 5×u64, затем FanRPM, Power, Temperature (в 0,1 °C), PowerStateOverride
        let mut perf = [0u8; 64];
        let mut q = QueryInfo { handle: open.handle, ty: 62 /*KMTQAITYPE_ADAPTERPERFDATA*/, data: perf.as_mut_ptr() as *mut c_void, size: perf.len() as u32 };
        let ok = (k.query)(&mut q) == 0;
        let mut h = open.handle;
        (k.close)(&mut h);
        if !ok {
            return None;
        }
        let t = u32::from_le_bytes([perf[56], perf[57], perf[58], perf[59]]);
        (t > 0 && t < 1500).then_some(t as f32 / 10.0)
    }
}

/// PCI-адрес (шина, устройство, функция) адаптера с данным LUID через D3DKMT: то же число, что SetupAPI даёт
/// для устройства.
fn adapter_address(luid: (u32, i32)) -> Option<(u32, u32, u32)> {
    #[repr(C)]
    struct Address { bus: u32, device: u32, function: u32 }
    let k = kmt()?;
    unsafe {
        let mut open = OpenFromLuid { low: luid.0, high: luid.1, handle: 0 };
        if (k.open)(&mut open) != 0 {
            return None;
        }
        let mut a = Address { bus: 0, device: 0, function: 0 };
        let mut q = QueryInfo { handle: open.handle, ty: 6 /*KMTQAITYPE_ADAPTERADDRESS*/, data: &mut a as *mut _ as *mut c_void, size: std::mem::size_of::<Address>() as u32 };
        let ok = (k.query)(&mut q) == 0;
        let mut h = open.handle;
        (k.close)(&mut h);
        ok.then_some((a.bus, a.device, a.function))
    }
}

/// Адрес-заглушка, который D3DKMT возвращает адаптеру без физического PCI-устройства (#4138).
const SENTINEL_ADDRESS: (u32, u32, u32) = (0xFFFF_FFFF, 0xFFFF, 0xFFFF);

/// Реальный PCI-адрес: заглушка — это отсутствие адреса, а не адрес.
fn valid_address(address: Option<(u32, u32, u32)>) -> Option<(u32, u32, u32)> {
    address.filter(|a| *a != SENTINEL_ADDRESS)
}

/// Что отличает адаптеры друг от друга при перечислении.
#[derive(Clone, Debug, PartialEq)]
struct AdapterKey { name: String, dedicated: u64, shared: u64, address: Option<(u32, u32, u32)> }

impl AdapterKey {
    /// Одна физическая карта может показываться под несколькими adapter ID с тем же PCI-адресом (#59), а две
    /// одинаковые карты совпадают именем и памятью, но не адресом (#1152). Без адреса решают имя и память;
    /// заглушка (#4138) адресом не считается и потому не отделяет фантом от физической карты.
    fn same(&self, other: &Self) -> bool {
        match (valid_address(self.address), valid_address(other.address)) {
            (Some(a), Some(b)) => a == b,
            _ => self.name == other.name && self.dedicated == other.dedicated && self.shared == other.shared,
        }
    }
}

/// Индексы адаптеров, которые остаются после удаления дублей. Дубль с валидным адресом заменяет более ранний
/// с тем же именем и памятью, но без адреса: фантом (#4138) мог прийти раньше физической карты.
fn dedup(keys: &[AdapterKey]) -> Vec<usize> {
    let mut kept: Vec<usize> = vec![];
    for (i, key) in keys.iter().enumerate() {
        match kept.iter().position(|&j| keys[j].same(key)) {
            Some(slot) if valid_address(key.address).is_some() && valid_address(keys[kept[slot]].address).is_none() => kept[slot] = i,
            Some(_) => {}
            None => kept.push(i),
        }
    }
    kept
}


/// Видеоадаптеры (кроме программного Microsoft Basic Render Driver) в порядке DXGI.
pub fn adapters() -> Vec<Adapter> {
    let mut out = vec![];
    let mut keys: Vec<AdapterKey> = vec![];
    // DXGI-адаптеры сразу не освобождаем: проба DirectX нужна только выжившим после dedup, указатели держим до конца перечисления.
    let mut probes: Vec<*mut c_void> = vec![];
    let mut keep: Vec<usize> = vec![];
    let locs = locations();
    unsafe {
        let mut factory: *mut c_void = null_mut();
        if CreateDXGIFactory1(&IID_IDXGIFACTORY1, &mut factory) != 0 || factory.is_null() {
            return out;
        }
        let enum1: unsafe extern "system" fn(*mut c_void, u32, *mut *mut c_void) -> i32 = vtbl(factory, 12);
        let mut i = 0;
        loop {
            let mut ad: *mut c_void = null_mut();
            if enum1(factory, i, &mut ad) != 0 || ad.is_null() {
                break;
            }
            i += 1;
            // DXGI_ADAPTER_DESC1 (x64): Description[128] u16 @0, VendorId @256, DedicatedVideoMemory @272, SharedSystemMemory @288, LUID @296, Flags @304
            let mut d = [0u8; 312];
            let get_desc1: unsafe extern "system" fn(*mut c_void, *mut u8) -> i32 = vtbl(ad, 10);
            if get_desc1(ad, d.as_mut_ptr()) == 0 {
                let w: Vec<u16> = d[..256].as_chunks::<2>().0.iter().map(|c| u16::from_le_bytes([c[0], c[1]])).take_while(|&c| c != 0).collect();
                let name = String::from_utf16_lossy(&w);
                let u64_at = |o: usize| u64::from_le_bytes(d[o..o + 8].try_into().unwrap());
                let flags = u32::from_le_bytes([d[304], d[305], d[306], d[307]]);
                let luid = (u32::from_le_bytes([d[296], d[297], d[298], d[299]]), i32::from_le_bytes([d[300], d[301], d[302], d[303]]));
                let key = AdapterKey { name: name.clone(), dedicated: u64_at(272), shared: u64_at(288), address: adapter_address(luid) };
                if flags & 2 == 0 && !name.to_lowercase().contains("basic render") {
                    let location = valid_address(key.address).and_then(|a| locs.iter().find(|l| l.1 == a)).or_else(|| locs.iter().find(|l| l.0.eq_ignore_ascii_case(&name))).map(|l| l.2.clone()).unwrap_or_default();
                    keys.push(key);
                    probes.push(ad);
                    out.push(Adapter {
                        location,
                        dx: String::new(), // проба ниже, только для выживших после dedup
                        vendor: u32::from_le_bytes([d[256], d[257], d[258], d[259]]),
                        luid,
                        dedicated: u64_at(272),
                        shared: u64_at(288),
                        name,
                        npu: false,
                        software: (flags & 3) != 0,
                    });
                } else {
                    release(ad);
                }
            } else {
                release(ad);
            }
        }
        // Дубли убираем после перечисления: тогда физическая карта старше фантома с заглушкой в обоих порядках (#4138).
        // Проба DirectX — только для выживших: дубли (#59, #4138) её не платят.
        keep = dedup(&keys);
        for (i, a) in out.iter_mut().enumerate() {
            if keep.contains(&i) {
                a.dx = directx_level(probes[i]);
            }
        }
        for p in probes {
            release(p);
        }
        release(factory);
    }
    out.into_iter().enumerate().filter(|(i, _)| keep.contains(i)).map(|(_, a)| a).collect()
}

#[cfg(test)]
mod tests;
