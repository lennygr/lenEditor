//! GPU preview on a UIKit view (Metal through wgpu). The Swift side owns the view and
//! calls these functions from the main thread only.

use std::ffi::c_void;
use std::ptr::NonNull;

use len_render::DevelopRenderer;

use crate::LenSession;

pub struct LenPreview {
    surface: wgpu::Surface<'static>,
    device: wgpu::Device,
    queue: wgpu::Queue,
    config: wgpu::SurfaceConfiguration,
    renderer: DevelopRenderer,
}

/// Creates a preview drawing into `ui_view` (a `UIView*`, ideally backed by a `CAMetalLayer`),
/// `width`×`height` in pixels. Returns null if no GPU surface can be made.
///
/// # Safety
/// `ui_view` must be a live `UIView*` that outlives the preview.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn len_preview_new(
    ui_view: *mut c_void,
    width: u32,
    height: u32,
) -> *mut LenPreview {
    let Some(view) = NonNull::new(ui_view) else {
        return std::ptr::null_mut();
    };
    let result = std::panic::catch_unwind(|| unsafe { create(view, width.max(1), height.max(1)) });
    let out = match result {
        Ok(Some(p)) => Box::into_raw(Box::new(p)),
        Ok(None) => std::ptr::null_mut(),
        Err(e) => {
            let msg = e
                .downcast_ref::<&str>()
                .map(|s| s.to_string())
                .or_else(|| e.downcast_ref::<String>().cloned())
                .unwrap_or_default();
            log(&format!("panic: {msg}"));
            std::ptr::null_mut()
        }
    };
    out
}

/// Diagnostic line on stdout, flushed at once (the CI simulator run collects stdout).
fn log(msg: &str) {
    use std::io::Write;
    let mut out = std::io::stdout().lock();
    let _ = writeln!(out, "len_preview_new: {msg}");
    let _ = out.flush();
}

unsafe fn create(view: NonNull<c_void>, width: u32, height: u32) -> Option<LenPreview> {
    log(&format!(
        "backends compiled {:?}",
        wgpu::Instance::enabled_backend_features()
    ));
    let instance = wgpu::Instance::new(wgpu::InstanceDescriptor {
        backends: wgpu::Backends::METAL,
        ..wgpu::InstanceDescriptor::new_without_display_handle()
    });
    log(&format!("{width}x{height}"));
    let handle = raw_window_handle::UiKitWindowHandle::new(view);
    let surface = unsafe {
        instance.create_surface_unsafe(wgpu::SurfaceTargetUnsafe::RawHandle {
            raw_display_handle: Some(raw_window_handle::RawDisplayHandle::UiKit(
                raw_window_handle::UiKitDisplayHandle::new(),
            )),
            raw_window_handle: raw_window_handle::RawWindowHandle::UiKit(handle),
        })
    }
    .map_err(|e| log(&format!("surface: {e}")))
    .ok()?;
    log("surface ok");
    let adapter = pollster::block_on(instance.request_adapter(&wgpu::RequestAdapterOptions {
        compatible_surface: Some(&surface),
        ..Default::default()
    }))
    .map_err(|e| log(&format!("adapter: {e}")))
    .ok()?;
    log(&format!("adapter {:?}", adapter.get_info()));
    // Downlevel limits: the iOS simulator and older iPhones do not reach the WebGPU defaults.
    let desc = wgpu::DeviceDescriptor {
        required_limits: wgpu::Limits::downlevel_defaults().using_resolution(adapter.limits()),
        ..Default::default()
    };
    let (device, queue) = pollster::block_on(adapter.request_device(&desc))
        .map_err(|e| log(&format!("device: {e}")))
        .ok()?;
    let Some(mut config) = surface.get_default_config(&adapter, width, height) else {
        log("surface not supported by adapter");
        return None;
    };
    // Prefer a hardware-sRGB format so blending and sampling stay in linear light.
    let caps = surface.get_capabilities(&adapter);
    if let Some(f) = caps
        .formats
        .iter()
        .copied()
        .find(wgpu::TextureFormat::is_srgb)
    {
        config.format = f;
    }
    config.present_mode = wgpu::PresentMode::Fifo;
    surface.configure(&device, &config);
    let renderer = DevelopRenderer::new(&device, config.format);
    log(&format!("ok, format {:?}", config.format));
    Some(LenPreview {
        surface,
        device,
        queue,
        config,
        renderer,
    })
}

/// # Safety
/// `p` must come from [`len_preview_new`] and not be used afterwards.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn len_preview_free(p: *mut LenPreview) {
    if !p.is_null() {
        drop(unsafe { Box::from_raw(p) });
    }
}

/// # Safety
/// `p` must be a live preview.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn len_preview_resize(p: *mut LenPreview, width: u32, height: u32) {
    let Some(p) = (unsafe { p.as_mut() }) else {
        return;
    };
    if width == 0 || height == 0 || (width == p.config.width && height == p.config.height) {
        return;
    }
    p.config.width = width;
    p.config.height = height;
    p.surface.configure(&p.device, &p.config);
}

/// Uploads an 8-bit sRGB RGBA photo for the preview (`len == width * height * 4`).
///
/// # Safety
/// `p` must be a live preview; `rgba` must point to `len` readable bytes.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn len_preview_set_photo(
    p: *mut LenPreview,
    rgba: *const u8,
    len: usize,
    width: u32,
    height: u32,
) -> bool {
    let Some(p) = (unsafe { p.as_mut() }) else {
        return false;
    };
    if rgba.is_null() {
        return false;
    }
    let bytes = unsafe { std::slice::from_raw_parts(rgba, len) };
    p.renderer
        .set_photo(&p.device, &p.queue, bytes, width, height)
}

/// Draws the session's current develop settings and presents. Returns false if the frame was skipped.
///
/// # Safety
/// `p` and `s` must be live.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn len_preview_render(p: *mut LenPreview, s: *const LenSession) -> bool {
    let (Some(p), Some(s)) = (unsafe { p.as_mut() }, unsafe { s.as_ref() }) else {
        return false;
    };
    let frame = match p.surface.get_current_texture() {
        wgpu::CurrentSurfaceTexture::Success(f) | wgpu::CurrentSurfaceTexture::Suboptimal(f) => f,
        _ => {
            p.surface.configure(&p.device, &p.config);
            return false;
        }
    };
    let view = frame.texture.create_view(&Default::default());
    let mut enc = p.device.create_command_encoder(&Default::default());
    p.renderer.draw(
        &p.queue,
        &mut enc,
        &view,
        (p.config.width, p.config.height),
        &s.doc,
    );
    p.queue.submit([enc.finish()]);
    p.queue.present(frame);
    true
}
