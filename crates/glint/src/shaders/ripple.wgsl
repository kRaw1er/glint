// ---- ripple: boundless soft blurred click-glow bloom ------------------------------------------
// Expands smoothly from the click origin as a blurred radial light (no hard circular edge) until
// it softly fills the button and dissolves into the glass.

@fragment
fn fs_ripple(@builtin(position) frag: vec4<f32>) -> @location(0) vec4<f32> {
    let k = max(u.misc.w, 0.5);
    let p = frag.xy;
    let half = u.rect.zw * 0.5;
    let q = p - (u.rect.xy + half);
    let sd = sd_rounded(q, half, u.radii);
    let clipped = rect_clip(p);
    let cov = clamp(0.5 - sd, 0.0, 1.0) * clipped;
    if (cov <= 0.0) { discard; }

    let age = max(u.p0.z, 0.0);
    let dur = max(u.p0.w, 0.05);
    let prog = clamp(age / dur, 0.0, 1.0);
    if (prog >= 1.0) { discard; }

    let origin = u.rect.xy + u.p0.xy;
    let d_px = length(p - origin);

    let min_side = max(min(u.rect.z, u.rect.w), 8.0 * k);
    let diag = max(length(u.rect.zw), min_side);

    // Smooth exponential bloom from a small soft spot at the pointer into the entire button.
    let spread_e = 1.0 - exp(-age * 7.2);
    let sigma = mix(min_side * 0.24, diag * 1.08, spread_e);

    // Fast silky rise, natural exponential decay, clean fade to zero.
    let rise = smoothstep(0.0, 0.05, age);
    let decay = exp(-max(age - 0.04, 0.0) * 5.0) * (1.0 - smoothstep(0.70, 1.0, prog));
    let env = rise * decay;

    // Pure boundless Gaussian bloom plus gentle full-button ambient wash.
    let n = d_px / max(sigma, 1.0);
    let core = exp(-n * n * 1.45);
    let soft_tail = exp(-n * n * 0.38) * 0.34;
    let wash = spread_e * 0.22;

    // Subtle specular rim catch as the expanding glow touches the button's edge.
    let dist_edge = max(-sd, 0.0);
    let rim_w = 1.6 * k;
    let rim = (1.0 - smoothstep(0.0, rim_w, dist_edge)) * (0.25 + 0.75 * core) * 0.55;

    let intensity = clamp((core * 0.85 + soft_tail + wash + rim) * env * u.tint.a, 0.0, 0.65);
    let col = work(u.tint.rgb);
    let a = cov * intensity;
    return vec4<f32>(col * a, a);
}
