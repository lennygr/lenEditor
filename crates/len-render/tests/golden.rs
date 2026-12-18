//! GPU vs CPU: the develop shader must match `len_photo::develop_pixel`.
//! Needs a GPU adapter (on Linux CI: Mesa lavapipe). Without one the test fails
//! only when `LEN_REQUIRE_GPU=1`, otherwise it reports and returns.

use len_photo::{DevelopSettings, demo_pixel, develop_pixel};
use len_render::DevelopRenderer;

const W: u32 = 64;
const H: u32 = 48;

fn gpu() -> Option<(wgpu::Device, wgpu::Queue)> {
    let instance = wgpu::Instance::default();
    let adapter =
        pollster::block_on(instance.request_adapter(&wgpu::RequestAdapterOptions::default()))
            .ok()?;
    pollster::block_on(adapter.request_device(&wgpu::DeviceDescriptor::default())).ok()
}

fn render(device: &wgpu::Device, queue: &wgpu::Queue, s: &DevelopSettings) -> Vec<f32> {
    let format = wgpu::TextureFormat::Rgba32Float;
    let renderer = DevelopRenderer::new(device, format);
    let target = device.create_texture(&wgpu::TextureDescriptor {
        label: None,
        size: wgpu::Extent3d {
            width: W,
            height: H,
            depth_or_array_layers: 1,
        },
        mip_level_count: 1,
        sample_count: 1,
        dimension: wgpu::TextureDimension::D2,
        format,
        usage: wgpu::TextureUsages::RENDER_ATTACHMENT | wgpu::TextureUsages::COPY_SRC,
        view_formats: &[],
    });
    let row = W * 16; // 64 × 16 = 1024, already a multiple of 256
    let buf = device.create_buffer(&wgpu::BufferDescriptor {
        label: None,
        size: u64::from(row * H),
        usage: wgpu::BufferUsages::COPY_DST | wgpu::BufferUsages::MAP_READ,
        mapped_at_creation: false,
    });
    let mut enc = device.create_command_encoder(&Default::default());
    renderer.draw(
        queue,
        &mut enc,
        &target.create_view(&Default::default()),
        (W, H),
        s,
    );
    enc.copy_texture_to_buffer(
        target.as_image_copy(),
        wgpu::TexelCopyBufferInfo {
            buffer: &buf,
            layout: wgpu::TexelCopyBufferLayout {
                offset: 0,
                bytes_per_row: Some(row),
                rows_per_image: Some(H),
            },
        },
        wgpu::Extent3d {
            width: W,
            height: H,
            depth_or_array_layers: 1,
        },
    );
    queue.submit([enc.finish()]);
    buf.slice(..)
        .map_async(wgpu::MapMode::Read, |r| r.expect("map"));
    device
        .poll(wgpu::PollType::wait_indefinitely())
        .expect("poll");
    let data = buf.slice(..).get_mapped_range().expect("mapped");
    bytemuck_cast(&data)
}

fn bytemuck_cast(b: &[u8]) -> Vec<f32> {
    b.as_chunks::<4>()
        .0
        .iter()
        .map(|c| f32::from_le_bytes(*c))
        .collect()
}

#[test]
fn gpu_matches_cpu_reference() {
    let Some((device, queue)) = gpu() else {
        assert!(
            std::env::var("LEN_REQUIRE_GPU").is_err(),
            "LEN_REQUIRE_GPU set but no GPU adapter"
        );
        eprintln!("no GPU adapter: golden test not run");
        return;
    };
    let cases = [
        DevelopSettings::default(),
        DevelopSettings {
            exposure: 1.3,
            contrast: 40.0,
            temperature: -30.0,
            saturation: 25.0,
        },
        DevelopSettings {
            exposure: -2.0,
            contrast: -60.0,
            temperature: 80.0,
            saturation: -100.0,
        },
    ];
    for s in cases {
        let px = render(&device, &queue, &s);
        let mut worst = 0f32;
        for y in 0..H {
            for x in 0..W {
                let cpu = develop_pixel(&s, demo_pixel(x as f32 / W as f32, y as f32 / H as f32));
                let i = ((y * W + x) * 4) as usize;
                for c in 0..3 {
                    worst = worst.max((px[i + c] - cpu[c]).abs() / cpu[c].abs().max(1e-3).max(1.0));
                }
            }
        }
        assert!(worst < 1e-3, "{s:?}: worst difference {worst}");
    }
}
