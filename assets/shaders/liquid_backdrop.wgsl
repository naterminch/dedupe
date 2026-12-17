// The luminous ambient canvas behind the glass: soft pools of colour drifting
// slowly over a pearlescent base. Light mode is airy pastel (sky, lilac,
// mint, blush); dark mode is a deep midnight field with saturated glows.
// Glass surfaces blur and refract this field, so it is never flat colour.
// A GPU renders it with nsh.time; when motion is reduced the host pauses the
// clock and the same field rests in place.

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

fn fbm(p: vec2f) -> f32 {
    return value_noise(p) * 0.55
        + value_noise(p * 2.03 + vec2f(7.1, 3.4)) * 0.28
        + value_noise(p * 4.11 - vec2f(2.7, 9.2)) * 0.17;
}

// A soft pool of colour around `centre`; `radius` is its falloff in canvas
// heights.
fn pool(p: vec2f, centre: vec2f, radius: f32) -> f32 {
    let d = length(p - centre);
    let k = clamp(1.0 - d / radius, 0.0, 1.0);
    return k * k * (3.0 - 2.0 * k);
}

fn shade(uv: vec2f) -> vec4f {
    let aspect = nsh.size.x / max(nsh.size.y, 1.0);
    let p = (uv - vec2f(0.5, 0.5)) * vec2f(aspect, 1.0);
    let t = nsh.time * 0.045 + 1.7;

    // Slow organic warp keeps the pools from moving on straight lines.
    let warp = vec2f(
        fbm(p * 1.6 + vec2f(t * 0.23, 1.3)) - 0.5,
        fbm(p * 1.6 + vec2f(5.2, -t * 0.19)) - 0.5,
    );
    let q = p + warp * 0.22;

    let is_dark = uniforms.dark > 0.5;

    // Base canvas: pearlescent light, midnight dark.
    let light_base = mix(
        vec3f(0.82, 0.89, 1.00),
        vec3f(0.96, 0.86, 0.97),
        clamp(uv.x * 0.55 + uv.y * 0.45, 0.0, 1.0),
    );
    let dark_base = mix(
        vec3f(0.018, 0.032, 0.085),
        vec3f(0.060, 0.045, 0.145),
        clamp(uv.x * 0.55 + uv.y * 0.45, 0.0, 1.0),
    );
    var col = select(light_base, dark_base, is_dark);

    // Five drifting colour pools, each on its own slow orbit. Their weights
    // are normalised before they tint the canvas: overlapping pools choose a
    // pastel hue instead of adding into a saturated hotspot, so text drawn
    // straight on the canvas keeps its contrast as the field moves.
    let c = vec2f(aspect * 0.5, 0.5);
    let p1 = c + vec2f(cos(t * 0.90 + 0.2) * 0.34, sin(t * 0.70 + 1.1) * 0.24 - 0.10);
    let p2 = c + vec2f(cos(t * 0.62 + 2.4) * 0.38, sin(t * 0.83 + 0.4) * 0.22 + 0.14);
    let p3 = c + vec2f(cos(t * 0.51 + 4.0) * 0.30, sin(t * 0.57 + 3.2) * 0.26 + 0.02);
    let p4 = c + vec2f(cos(t * 0.73 + 5.1) * 0.40, sin(t * 0.65 + 2.2) * 0.18 - 0.18);
    let p5 = c + vec2f(cos(t * 0.44 + 1.6) * 0.26, sin(t * 0.92 + 4.8) * 0.27 + 0.16);

    let w1 = pool(q, p1, 0.52);
    let w2 = pool(q, p2, 0.48);
    let w3 = pool(q, p3, 0.46);
    let w4 = pool(q, p4, 0.55);
    let w5 = pool(q, p5, 0.44);
    let weight_sum = w1 + w2 + w3 + w4 + w5;
    let norm = max(weight_sum, 0.0001);

    // Light pools are airy pastels; dark pools are saturated glows kept under
    // a low ceiling so the backdrop stays a midnight field, never a bright
    // sheet behind light ink.
    let light_col = (vec3f(0.50, 0.73, 1.00) * w1
        + vec3f(0.73, 0.58, 1.00) * w2
        + vec3f(0.44, 0.85, 0.92) * w3
        + vec3f(1.00, 0.62, 0.80) * w4
        + vec3f(1.00, 0.80, 0.50) * w5) / norm;
    let dark_col = (vec3f(0.08, 0.32, 1.00) * w1
        + vec3f(0.46, 0.20, 1.00) * w2
        + vec3f(0.04, 0.62, 0.86) * w3
        + vec3f(0.86, 0.18, 0.60) * w4
        + vec3f(0.96, 0.45, 0.12) * w5) / norm;

    if (is_dark) {
        let glow = clamp(weight_sum * 0.34, 0.0, 0.66);
        col = clamp(col + dark_col * glow * 0.62, vec3f(0.0), vec3f(1.0));
    } else {
        let wash = clamp(weight_sum * 0.30, 0.0, 0.42);
        col = mix(col, light_col, wash);
    }

    // A soft specular veil near the top-left, as light over glass.
    let sheen = clamp(1.0 - length(uv - vec2f(0.18, 0.10)) * 1.2, 0.0, 1.0);
    let sheen_col = select(vec3f(1.0, 1.0, 1.0), vec3f(0.55, 0.72, 1.0), is_dark);
    col += sheen_col * sheen * sheen * 0.05;

    return vec4f(clamp(col, vec3f(0.0), vec3f(1.0)), 1.0);
}
