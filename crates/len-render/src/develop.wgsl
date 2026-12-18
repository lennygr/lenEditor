// GPU twin of len_photo::develop_pixel / demo_pixel. Keep the maths identical.

struct Params {
    exposure: f32,
    contrast: f32,
    temperature: f32,
    saturation: f32,
    size: vec2<f32>,
    // 1 = sample the uploaded photo, 0 = procedural demo image
    use_image: u32,
    // 1 = target is not an sRGB format, so encode here
    encode_srgb: u32,
};

@group(0) @binding(0) var<uniform> p: Params;
@group(0) @binding(1) var photo: texture_2d<f32>;
@group(0) @binding(2) var photo_sampler: sampler;

@vertex
fn vs(@builtin(vertex_index) i: u32) -> @builtin(position) vec4<f32> {
    let xy = vec2<f32>(f32((i << 1u) & 2u), f32(i & 2u));
    return vec4<f32>(xy * 2.0 - 1.0, 0.0, 1.0);
}

fn demo(u: f32, v: f32) -> vec3<f32> {
    return vec3<f32>(0.02 + 0.5 * u * u, 0.05 + 0.3 * (1.0 - v), 0.08 + 0.4 * v * (1.0 - u));
}

fn develop(rgb: vec3<f32>) -> vec3<f32> {
    let gain = exp2(p.exposure);
    let t = p.temperature / 100.0 * 0.2;
    var c = vec3<f32>(rgb.r * gain * (1.0 + t), rgb.g * gain, rgb.b * gain * (1.0 - t));
    let k = 1.0 + p.contrast / 100.0;
    let pivot = 0.18;
    c = max(pivot * pow(max(c, vec3<f32>(0.0)) / pivot, vec3<f32>(k)), vec3<f32>(0.0));
    let luma = 0.2126 * c.r + 0.7152 * c.g + 0.0722 * c.b;
    let sat = 1.0 + p.saturation / 100.0;
    return max(vec3<f32>(luma) + (c - vec3<f32>(luma)) * sat, vec3<f32>(0.0));
}

fn to_srgb(v: vec3<f32>) -> vec3<f32> {
    let x = clamp(v, vec3<f32>(0.0), vec3<f32>(1.0));
    return select(1.055 * pow(x, vec3<f32>(1.0 / 2.4)) - 0.055, 12.92 * x, x <= vec3<f32>(0.0031308));
}

@fragment
fn fs(@builtin(position) pos: vec4<f32>) -> @location(0) vec4<f32> {
    let uv = (pos.xy - vec2<f32>(0.5)) / p.size;
    var lin: vec3<f32>;
    if p.use_image == 1u {
        // The photo texture is an *Srgb format, so sampling returns linear values.
        lin = textureSampleLevel(photo, photo_sampler, (pos.xy) / p.size, 0.0).rgb;
    } else {
        lin = demo(uv.x, uv.y);
    }
    var out = develop(lin);
    if p.encode_srgb == 1u {
        out = to_srgb(out);
    }
    return vec4<f32>(out, 1.0);
}
