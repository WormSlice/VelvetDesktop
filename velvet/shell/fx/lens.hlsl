// The hole itself: bends the light of everything behind it (a point lens: two images and an Einstein ring), its
// shadow, the accretion disc seen almost edge-on with its far side lensed over the top, brighter on the side that
// comes toward you; and at the end the flash and the shock wave that bring the screen back.
Texture2D scene : register(t0);
Texture2D cap : register(t1);
float gauss(float x) { return exp(-x * x); }
float3 sky(float2 p) {
    float2 g = floor(p / (3.0 * S));
    return float3(0.75, 0.85, 1.0) * step(0.9975, hash(g)) * (0.4 + 0.6 * hash(g + 7.0));
}
float3 disc(float2 d, float R) {
    float3 acc = 0.0;
    float dop = 1.0 + 0.8 * clamp(-d.x / (R * 3.0), -1.0, 1.0);
    // The flat disc, nearly edge-on: its near half crosses in front of the shadow.
    float2 q = float2(d.x, d.y / 0.2); float qr = length(q) / R; float qa = atan2(q.y, q.x);
    float band = smoothstep(1.3, 1.6, qr) * (1.0 - smoothstep(2.4, 4.8, qr));
    float sp = t * 2.6 / pow(max(qr, 1.0), 1.5);
    float turb = fbm(float2(qa * 3.0 - sp * 2.0, qr * 2.6));
    float3 hot = lerp(float3(1.0, 0.38, 0.08), float3(1.0, 0.96, 0.88), 1.0 - smoothstep(1.4, 3.6, qr));
    float front = d.y > 0.0 ? 1.0 : smoothstep(R * 1.0, R * 1.05, length(d));
    acc += hot * band * (0.45 + 1.0 * turb) * dop * front * 1.35;
    // Its far side, bent over and under the shadow.
    float r = length(d) / R, a = atan2(d.y, d.x);
    float arc = 1.0 - smoothstep(-0.9, 0.2, sin(a)) + 0.4 * smoothstep(-0.2, 0.9, sin(a));
    float rt = fbm(float2(a * 5.0 + t * 2.0, r * 3.0));
    acc += lerp(float3(1.0, 0.45, 0.12), float3(1.0, 0.92, 0.8), rt) * gauss((r - 1.3) / 0.17) * arc * (0.45 + 0.9 * rt) * dop * 1.15;
    // Photon ring and a warm haze.
    acc += float3(1.0, 0.86, 0.66) * gauss((r - 1.035) / 0.022) * 1.3;
    acc += float3(1.0, 0.45, 0.18) * exp(-(r - 1.0) * 1.5) * 0.2 * step(1.0, r);
    return acc * disk;
}
float4 main(float4 pos : SV_Position) : SV_Target {
    float2 p = pos.xy, d = p - mid; float r = length(d);
    if (ret >= 0.0) {
        // Back: a shock wave runs out from the middle and the screen returns behind it.
        float rr = ret * maxr * 1.15, w = 70.0 * S;
        float wave = gauss((r - rr) / w);
        float2 off = normalize(d + 0.001) * wave * 36.0 * S * (1.0 - ret * 0.5);
        float2 uv = (p - off) / res, ca = off / res * 0.35;
        float3 c = float3(cap.SampleLevel(smp, uv + ca, 0).r, cap.SampleLevel(smp, uv, 0).g, cap.SampleLevel(smp, uv - ca, 0).b);
        float shown = 1.0 - smoothstep(rr - w * 0.6, rr + w * 1.4, r);
        c = c * shown + float3(0.75, 0.88, 1.0) * wave * 0.7 * (1.0 - ret) + float3(1.0, 0.95, 0.9) * flash * exp(-r / (maxr * 0.35));
        return float4(c, 1.0);
    }
    float R0 = max(R, 0.5), Re = R0 * 1.55;
    float3 col = 0.0;
    if (r > R0) {
        float2 src = mid + d / r * (r - Re * Re / r);
        float3 st = sky(src) * stars;
        if (all(src >= 0.0) && all(src < res)) {
            float4 sc = scene.SampleLevel(smp, src / res, 0);
            col = sc.rgb + st * (1.0 - sc.a);
        } else col = st;
        col *= 1.0 + 0.35 * gauss((r - Re) / (0.3 * R0));
        col *= smoothstep(R0, R0 * 1.1, r);
    }
    if (disk > 0.001) col += disc(d, R0);
    // The spark it is born from.
    col += float3(1.0, 0.9, 0.75) * exp(-r / (22.0 * S)) * spark + float3(0.8, 0.9, 1.0) * exp(-abs(d.y) / (2.0 * S)) * exp(-abs(d.x) / (260.0 * S)) * spark * 0.7;
    return float4(col + float3(1.0, 0.95, 0.9) * flash * exp(-r / (maxr * 0.45)), 1.0);
}
