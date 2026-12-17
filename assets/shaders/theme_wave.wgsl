// Light and dark changing like a ripple through water: a soft refractive
// wave rolls diagonally across the window, carrying the new appearance in
// its wake. Every point is always one side or the other, or both mixed, so
// the window is never empty. `sample_from` is the window before the change,
// `sample_to` after, `nsh.progress` how far the wave has travelled.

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

fn ripples(p: vec2f) -> f32 {
    let q = vec2f(0.8 * p.x - 0.6 * p.y, 0.6 * p.x + 0.8 * p.y);
    return value_noise(q / 120.0) * 0.55 + value_noise(q / 44.0 + 5.7) * 0.30
        + value_noise(q / 18.0 - 2.1) * 0.15;
}

fn shade(uv: vec2f) -> vec4f {
    let t = nsh.progress;
    let p = uv * nsh.size;
    let n = ripples(p);
    // Diagonal sweep from the top-left, its front softened by the ripples.
    let front = 0.55 + 0.35 * (0.55 * uv.x + 0.45 * uv.y) + 0.18 * (n - 0.5);
    let turned = smoothstep(front - 0.14, front + 0.16, t);
    // A slight chromatic refraction around the moving front.
    let band = smoothstep(front - 0.22, front, t) * (1.0 - smoothstep(front, front + 0.24, t));
    let bend = 0.006 * band * (n - 0.5);
    let shift = vec2f(bend, -bend * 0.7);
    let was = sample_from(clamp(uv + shift, vec2f(0.0), vec2f(1.0)));
    let now = sample_to(clamp(uv + shift, vec2f(0.0), vec2f(1.0)));
    var mixed = mix(was, now, turned);
    // A faint highlight riding the wave front, like light on water.
    mixed = vec4f(mixed.rgb + vec3f(0.08, 0.10, 0.14) * band, mixed.a);
    return mixed;
}
