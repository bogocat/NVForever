@group(0) @binding(0) var source: texture_2d<f32>;
@group(0) @binding(1) var<uniform> resolution: vec4<u32>;
@group(0) @binding(2) var linear_sampler: sampler;

@vertex fn vertex(@builtin(vertex_index) index: u32) -> @builtin(position) vec4<f32> {
    let p = vec2<f32>(f32((index << 1u) & 2u), f32(index & 2u));
    return vec4<f32>(p * 2.0 - 1.0, 0.0, 1.0);
}

fn bayer4(x: u32, y: u32) -> f32 {
    var m = array<f32, 16>(
        0.0, 8.0, 2.0, 10.0,
        12.0, 4.0, 14.0, 6.0,
        3.0, 11.0, 1.0, 9.0,
        15.0, 7.0, 13.0, 5.0,
    );
    return m[(x & 3u) + ((y & 3u) << 2u)];
}

@fragment fn fragment(@builtin(position) p: vec4<f32>) -> @location(0) vec4<f32> {
    let rs = vec2<f32>(resolution.xy);
    let os = vec2<f32>(resolution.zw);
    let uv = p.xy / os;
    var col: vec4<f32>;
    if PS1_MODE == 2u {
        let at = min(vec2<u32>(floor(uv * rs)), resolution.xy - vec2<u32>(1u));
        col = textureLoad(source, vec2<i32>(at), 0);
    } else if PS1_MODE == 1u {
        let scale = os / rs;
        let whole = fract(scale.x) < 0.01 && fract(scale.y) < 0.01;
        if whole {
            let at = min(vec2<u32>(floor(uv * rs)), resolution.xy - vec2<u32>(1u));
            col = textureLoad(source, vec2<i32>(at), 0);
        } else {
            col = textureSampleLevel(source, linear_sampler, uv, 0.0);
        }
    } else {
        col = textureSampleLevel(source, linear_sampler, uv, 0.0);
    }
    if PS1_DITHER != 0u {
        let levels = 31.0;
        let d = (bayer4(u32(p.x), u32(p.y)) / 16.0 - 0.5) / levels;
        let q = clamp(floor((col.rgb + vec3<f32>(d)) * levels + 0.5) / levels, vec3<f32>(0.0), vec3<f32>(1.0));
        col = vec4<f32>(q, col.a);
    }
    if PS1_SCANLINES != 0u {
        let sy = max(1u, resolution.w / max(1u, resolution.y));
        if sy >= 2u {
            if (u32(p.y) % sy) == (sy - 1u) {
                col = vec4<f32>(col.rgb * 0.78, col.a);
            }
        } else if (u32(p.y) & 1u) == 1u {
            col = vec4<f32>(col.rgb * 0.78, col.a);
        }
    }
    return col;
}
