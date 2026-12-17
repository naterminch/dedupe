// A clean-up settling: the old list dissolves through a gently refracting
// liquid field while the settled page coalesces behind it. `sample_from` is
// the list as it was, `sample_to` the list as it is now, `nsh.progress` how
// far the settle has run. Without a GPU nsh cross-fades; with reduce-motion
// on the outcome is simply there.

struct Uniforms {
    // 1 on the dark appearance.
    dark: f32,
}

fn hash21(p: vec2f) -> f32 {
    var q = fract(p * vec2f(123.34, 456.21));
    q += dot(q, q + 45.32);
    return fract(q.x * q.y);
}

fn value_noise(p: vec2f) -> f32 {
    let i = floor(p);
    let f = fract(p);
    let u = f * f * (3.0 - 2.0 * f);
    let a = hash21(i);
    let b = hash21(i + vec2f(1.0, 0.0));
    let c = hash21(i + vec2f(0.0, 1.0));
    let d = hash21(i + vec2f(1.0, 1.0));
    return mix(mix(a, b, u.x), mix(c, d, u.x), u.y);
}

fn field(p: vec2f) -> f32 {
    return value_noise(p / 64.0) * 0.55
        + value_noise(p / 26.0 + vec2f(4.3, 1.9)) * 0.30
        + value_noise(p / 11.0 - vec2f(2.2, 6.4)) * 0.15;
}

fn premultiplied(c: vec4f) -> vec4f {
    return vec4f(c.rgb * c.a, c.a);
}

fn shade(uv: vec2f) -> vec4f {
    let t = nsh.progress;
    let p = uv * nsh.size;
    let n = field(p);

    let was = sample_from(uv);
    let lum = dot(was.rgb, vec3f(0.2126, 0.7152, 0.0722));
    let ink = select(1.0 - lum, lum, uniforms.dark > 0.5) * was.a;
    let lets_go = max(0.03, 0.06 + 0.50 * n - 0.10 * ink);
    let held = 1.0 - smoothstep(lets_go, lets_go + 0.26, t);

    // What is still held warps a little as it dissolves, like a reflection
    // in moving water.
    let drift = vec2f(n - 0.5, (field(p + vec2f(17.0, 9.0)) - 0.5) * 0.8)
        * ((1.0 - held) * 5.0) / max(nsh.size, vec2f(1.0));
    let lifted = premultiplied(sample_from(uv + drift)) * held;

    let begins = 0.46 + 0.20 * (n - 0.5);
    let settled = smoothstep(begins, begins + 0.38, t);
    let now = premultiplied(sample_to(uv)) * settled;

    let mixed = now + lifted * (1.0 - now.a);
    if (mixed.a <= 0.0001) {
        return vec4f(0.0);
    }
    return vec4f(mixed.rgb / mixed.a, mixed.a);
}
