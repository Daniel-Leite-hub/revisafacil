use std::ffi::c_void;
use windows::core::PCWSTR;
use windows::Win32::Foundation::HINSTANCE;
use windows::Win32::Graphics::Gdi::{
    CreateBitmap, CreateDIBSection, DeleteObject, BITMAPINFO, BITMAPINFOHEADER, BI_RGB,
    DIB_RGB_COLORS, HBITMAP,
};
use windows::Win32::System::LibraryLoader::GetModuleHandleW;
use windows::Win32::UI::WindowsAndMessaging::{
    CreateIconIndirect, GetSystemMetrics, LoadImageW, HICON, ICONINFO, IMAGE_ICON, LR_DEFAULTCOLOR,
    SM_CXICON, SM_CXSMICON, SM_CYICON, SM_CYSMICON,
};

const APP_ICON_RES_ID: PCWSTR = PCWSTR(1 as *const u16);

/// Carrega o ícone oficial multi-resolução embutido no `.exe` (ID 1) no tamanho exato da bandeja (DPI-aware).
pub fn load_tray_icon() -> Option<HICON> {
    unsafe {
        let hinst: HINSTANCE = GetModuleHandleW(None).ok()?.into();
        let cx = GetSystemMetrics(SM_CXSMICON).max(16);
        let cy = GetSystemMetrics(SM_CYSMICON).max(16);
        if let Ok(h) = LoadImageW(hinst, APP_ICON_RES_ID, IMAGE_ICON, cx, cy, LR_DEFAULTCOLOR) {
            if !h.0.is_null() {
                return Some(HICON(h.0));
            }
        }
    }
    create_fallback_icon()
}

/// Carrega o ícone oficial em tamanho de janela/barra de tarefas (32/48px).
pub fn load_window_icon() -> Option<HICON> {
    unsafe {
        let hinst: HINSTANCE = GetModuleHandleW(None).ok()?.into();
        let cx = GetSystemMetrics(SM_CXICON).max(32);
        let cy = GetSystemMetrics(SM_CYICON).max(32);
        if let Ok(h) = LoadImageW(hinst, APP_ICON_RES_ID, IMAGE_ICON, cx, cy, LR_DEFAULTCOLOR) {
            if !h.0.is_null() {
                return Some(HICON(h.0));
            }
        }
    }
    create_fallback_icon()
}

/// Fallback procedural caso o executável seja rodado sem o recurso `.rc` embutido.
fn create_fallback_icon() -> Option<HICON> {
    const SIZE: i32 = 32;
    let mut bmi = BITMAPINFO::default();
    bmi.bmiHeader.biSize = std::mem::size_of::<BITMAPINFOHEADER>() as u32;
    bmi.bmiHeader.biWidth = SIZE;
    bmi.bmiHeader.biHeight = -SIZE;
    bmi.bmiHeader.biPlanes = 1;
    bmi.bmiHeader.biBitCount = 32;
    bmi.bmiHeader.biCompression = BI_RGB.0;

    unsafe {
        let mut bits_ptr: *mut c_void = std::ptr::null_mut();
        let color_bmp: HBITMAP =
            CreateDIBSection(None, &bmi, DIB_RGB_COLORS, &mut bits_ptr, None, 0).ok()?;
        if bits_ptr.is_null() {
            let _ = DeleteObject(color_bmp);
            return None;
        }

        let pixels = std::slice::from_raw_parts_mut(bits_ptr as *mut u8, (SIZE * SIZE * 4) as usize);

        for y in 0..SIZE {
            for x in 0..SIZE {
                let fx = x as f32 + 0.5;
                let fy = y as f32 + 0.5;
                let qx = (fx - 16.0).abs() - 14.25 + 6.75;
                let qy = (fy - 16.0).abs() - 14.25 + 6.75;
                let d_box = qx.max(0.0).hypot(qy.max(0.0)) + qx.max(qy).min(0.0) - 6.75;

                let idx = ((y * SIZE + x) * 4) as usize;
                if d_box <= 1.0 {
                    let edge_a = ((0.5 - d_box).clamp(0.0, 1.0) * 255.0) as u8;
                    let t = ((fx + fy) / 64.0).clamp(0.0, 1.0);
                    let mut r = 29.0 * (1.0 - t) + 14.0 * t;
                    let mut g = 78.0 * (1.0 - t) + 165.0 * t;
                    let mut b = 216.0 * (1.0 - t) + 233.0 * t;

                    let d1 = dist_to_segment(fx, fy, 7.8, 18.8, 13.2, 24.0);
                    let d2 = dist_to_segment(fx, fy, 13.2, 24.0, 24.2, 11.5);
                    let d_chk = d1.min(d2);
                    if d_chk <= 2.4 {
                        let k = ((2.4 - d_chk) / 1.1).clamp(0.0, 1.0);
                        r += (255.0 - r) * k;
                        g += (255.0 - g) * k;
                        b += (255.0 - b) * k;
                    }

                    pixels[idx] = b as u8;
                    pixels[idx + 1] = g as u8;
                    pixels[idx + 2] = r as u8;
                    pixels[idx + 3] = edge_a;
                } else {
                    pixels[idx..idx + 4].fill(0);
                }
            }
        }

        let mask_bmp = CreateBitmap(SIZE, SIZE, 1, 1, None);
        let icon_info = ICONINFO {
            fIcon: true.into(),
            xHotspot: 0,
            yHotspot: 0,
            hbmMask: mask_bmp,
            hbmColor: color_bmp,
        };
        let icon = CreateIconIndirect(&icon_info).ok();
        let _ = DeleteObject(color_bmp);
        let _ = DeleteObject(mask_bmp);
        icon
    }
}

fn dist_to_segment(px: f32, py: f32, ax: f32, ay: f32, bx: f32, by: f32) -> f32 {
    let abx = bx - ax;
    let aby = by - ay;
    let apx = px - ax;
    let apy = py - ay;
    let ab_len_sq = abx * abx + aby * aby;
    if ab_len_sq == 0.0 {
        return (apx * apx + apy * apy).sqrt();
    }
    let t = ((apx * abx + apy * aby) / ab_len_sq).clamp(0.0, 1.0);
    let cx = ax + t * abx;
    let cy = ay + t * aby;
    ((px - cx).powi(2) + (py - cy).powi(2)).sqrt()
}
