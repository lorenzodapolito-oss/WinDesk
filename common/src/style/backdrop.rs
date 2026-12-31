//! GDI style backdrop painter and Win32 acrylic glass composition helper.
use super::{Style, mix, pal, rgb, style};

/// # Safety
/// `dc` must be a valid device context for the whole call.
pub unsafe fn backdrop(dc: windows_sys::Win32::Graphics::Gdi::HDC, r: windows_sys::Win32::Foundation::RECT, _scale: f32) {
    use windows_sys::Win32::Graphics::GdiPlus::*;
    let s = style();
    let ruby = s == Style::Ruby;
    let glows = s.glows();
    if !ruby && glows.is_none() {
        return;
    }
    let mut g: *mut GpGraphics = std::ptr::null_mut();
    if unsafe { GdipCreateFromHDC(dc, &mut g) } != 0 || g.is_null() {
        return;
    }
    // the glows and the lattice reach far past `r`: unclipped, a thin strip cost as much as the whole window
    unsafe { GdipSetClipRectI(g, r.left, r.top, r.right - r.left, r.bottom - r.top, CombineModeIntersect) };
    let argb = |c: u32, a: f32| ((a.clamp(0.0, 1.0) * 255.0) as u32) << 24 | (c & 255) << 16 | (c & 0xFF00) | (c >> 16 & 255);
    if let Some(glows) = glows {
        unsafe {
            tinted(g, r, glows, argb);
            GdipDeleteGraphics(g);
        }
        return;
    }
    if ruby {
        // smooth: a vertical ruby gradient (lighter on top, near-black garnet below) and a soft gloss over the upper third
        let (x, y, w, h) = (r.left, r.top, (r.right - r.left).max(1), (r.bottom - r.top).max(1));
        let bg = pal().bg;
        unsafe {
            GdipSetSmoothingMode(g, SmoothingModeAntiAlias);
            let mut br: *mut GpLineGradient = std::ptr::null_mut();
            GdipCreateLineBrushI(&Point { X: x, Y: y }, &Point { X: x, Y: y + h }, argb(mix(bg, rgb(150, 18, 42), 0.62), 1.0), argb(mix(bg, rgb(0, 0, 0), 0.25), 1.0), WrapModeTileFlipXY, &mut br);
            GdipFillRectangleI(g, br as *mut GpBrush, x, y, w, h);
            GdipDeleteBrush(br as *mut GpBrush);
            let gh = (h / 3).max(1);
            GdipCreateLineBrushI(&Point { X: x, Y: y }, &Point { X: x, Y: y + gh }, argb(rgb(255, 255, 255), 0.09), argb(rgb(255, 255, 255), 0.0), WrapModeTileFlipXY, &mut br);
            GdipFillRectangleI(g, br as *mut GpBrush, x, y, w, gh);
            GdipDeleteBrush(br as *mut GpBrush);
            GdipDeleteGraphics(g);
        }
    }
}

/// The background of the Lagoon family: the plain colour with three soft glows, top left, right and bottom. The glows
/// are soft enough to be made at an eighth of the size and stretched: at full size a resize repainted for too long.
unsafe fn tinted(g: *mut windows_sys::Win32::Graphics::GdiPlus::GpGraphics, r: windows_sys::Win32::Foundation::RECT, glows: [u32; 3], argb: impl Fn(u32, f32) -> u32) {
    use windows_sys::Win32::Graphics::GdiPlus::*;
    const PARGB32: i32 = 0x000E_200B;
    let (w, h) = ((r.right - r.left).max(1), (r.bottom - r.top).max(1));
    let (sw, sh) = ((w / 8).max(2), (h / 8).max(2));
    unsafe {
        let mut bmp: *mut GpBitmap = std::ptr::null_mut();
        let mut small: *mut GpGraphics = std::ptr::null_mut();
        if GdipCreateBitmapFromScan0(sw, sh, 0, PARGB32, std::ptr::null(), &mut bmp) != 0 {
            return;
        }
        if GdipGetImageGraphicsContext(bmp as *mut GpImage, &mut small) != 0 {
            GdipDisposeImage(bmp as *mut GpImage);
            return;
        }
        let (x, y) = (0, 0);
        let (full, g, w, h) = (g, small, sw, sh);
        let mut solid: *mut GpSolidFill = std::ptr::null_mut();
        GdipCreateSolidFill(argb(pal().bg, 1.0), &mut solid);
        GdipFillRectangleI(g, solid as *mut GpBrush, x, y, w, h);
        GdipDeleteBrush(solid as *mut GpBrush);
        for (color, (at_x, at_y)) in glows.into_iter().zip([(0.05, 0.0), (1.0, 0.3), (0.35, 1.05)]) {
            let size = w.max(h) as f32 * 1.2;
            let mut path: *mut GpPath = std::ptr::null_mut();
            GdipCreatePath(FillModeAlternate, &mut path);
            GdipAddPathEllipse(path, x as f32 + w as f32 * at_x - size / 2.0, y as f32 + h as f32 * at_y - size / 2.0, size, size);
            let mut br: *mut GpPathGradient = std::ptr::null_mut();
            GdipCreatePathGradientFromPath(path, &mut br);
            if !br.is_null() {
                GdipSetPathGradientCenterColor(br, argb(color, 0.34));
                let (edge, mut n) = (argb(color, 0.0), 1);
                GdipSetPathGradientSurroundColorsWithCount(br, &edge, &mut n);
                GdipFillPath(g, br as *mut GpBrush, path);
                GdipDeleteBrush(br as *mut GpBrush);
            }
            GdipDeletePath(path);
        }
        GdipDeleteGraphics(g);
        let mut wrap: *mut GpImageAttributes = std::ptr::null_mut();
        GdipCreateImageAttributes(&mut wrap);
        GdipSetImageAttributesWrapMode(wrap, WrapModeTileFlipXY, 0, 0); // no fading toward the edges
        GdipSetInterpolationMode(full, InterpolationModeBilinear);
        GdipSetPixelOffsetMode(full, PixelOffsetModeHalf);
        let (dw, dh) = ((r.right - r.left).max(1), (r.bottom - r.top).max(1));
        GdipDrawImageRectRectI(full, bmp as *mut GpImage, r.left, r.top, dw, dh, 0, 0, sw, sh, UnitPixel, wrap, 0, std::ptr::null_mut());
        GdipDisposeImageAttributes(wrap);
        GdipDisposeImage(bmp as *mut GpImage);
    }
}

///
/// # Safety
/// `hwnd` must be a valid, live window handle for the duration of this call.
pub unsafe fn set_glass(hwnd: windows_sys::Win32::Foundation::HWND, tint: u32, alpha: Option<u8>) {
    use windows_sys::Win32::System::LibraryLoader::{GetModuleHandleW, GetProcAddress};
    #[repr(C)]
    struct Accent { state: u32, flags: u32, color: u32, anim: u32 }
    #[repr(C)]
    struct Data { attr: u32, data: *mut Accent, size: usize }
    type Swca = unsafe extern "system" fn(windows_sys::Win32::Foundation::HWND, *mut Data) -> i32;
    let u: Vec<u16> = "user32.dll\0".encode_utf16().collect();
    let Some(f) = (unsafe { GetProcAddress(GetModuleHandleW(u.as_ptr()), c"SetWindowCompositionAttribute".as_ptr() as *const u8) }) else { return };
    let f: Swca = unsafe { std::mem::transmute(f) };
    // ACCENT_ENABLE_ACRYLICBLURBEHIND (4) takes an ABGR tint; ACCENT_DISABLED (0) takes the glass away
    let (r, g, b) = (tint & 255, (tint >> 8) & 255, (tint >> 16) & 255);
    let mut a = match alpha {
        Some(al) => Accent { state: 4, flags: 2, color: (al as u32) << 24 | b << 16 | g << 8 | r, anim: 0 },
        None => Accent { state: 0, flags: 0, color: 0, anim: 0 },
    };
    let mut d = Data { attr: 19 /* WCA_ACCENT_POLICY */, data: &mut a, size: std::mem::size_of::<Accent>() };
    unsafe { f(hwnd, &mut d) };
}

