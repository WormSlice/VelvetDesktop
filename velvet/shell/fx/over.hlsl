float seg(float2 p, float2 a, float2 b) { float2 ab = b - a; float h = saturate(dot(p - a, ab) / max(dot(ab, ab), 1e-4)); return length(p - a - ab * h); }
float3 stroke(float2 p, float2 a, float2 b, float s0, float w) {
    float s = (t - s0) / SD;
    if (s < -0.7) return 0.0;
    float2 tip = lerp(a, b, saturate(s));
    float d = seg(p, a, tip);
    float fade = 1.0 - smoothstep(0.9, 2.6, s);
    float core = exp(-d * d / (2.0 * pow(2.4 * w * S, 2.0))) * step(0.0, s);
    float haze = exp(-d / (26.0 * w * S)) * 0.6 * step(0.0, s);
    float flare = exp(-length(p - tip) / (70.0 * w * S)) * (1.0 - smoothstep(0.9, 1.3, s)) * step(0.0, s);
    float pierce = exp(-length(p - a) / (90.0 * S)) * exp(-max(t - s0 + 0.08, 0.0) * 9.0) * step(s0 - 0.08, t);
    // The cut keeps burning until the glass gives way.
    float scar = exp(-d / (5.0 * S)) * step(1.0, s) * (0.22 + 0.9 * smoothstep(s0 + SD, T0, t)) * (1.0 - smoothstep(T0, T0 + 0.15, t));
    return float3(0.7, 0.86, 1.0) * (core * 1.6 + haze) * fade * w + (flare * 1.4 + pierce * 1.6) + float3(0.75, 0.9, 1.0) * scar;
}
float4 main(float4 pos : SV_Position) : SV_Target {
    float2 p = pos.xy;
    float3 add = 0.0;
    for (int k = 0; k < 4; k++) { float4 l = stroke_line(k); add += stroke(p, l.xy, l.zw, STARTS[k], k == 3 ? 1.6 : 1.0); }
    // A glint where the first blade will come through.
    add += float3(0.85, 0.93, 1.0) * (exp(-length(p) / (40.0 * S)) + exp(-abs(p.x - p.y) / (2.0 * S)) * exp(-length(p) / (160.0 * S))) * glint;
    // Vignette while it builds up.
    float vig = smoothstep(0.35, 0.8, length(p / res - 0.5)) * 0.45 * glint;
    return float4(add + flash, vig);
}
