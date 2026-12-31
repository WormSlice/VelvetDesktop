// Shards of glass (mode 0) and ash (mode 2). a,b: corners; c: seeds; d: centre, distance to the middle, start.
StructuredBuffer<Cell> cells : register(t0);
struct Out { float4 pos : SV_Position; float2 uv : TEXCOORD0; float2 q : TEXCOORD1; float4 tint : TEXCOORD2; float crack : TEXCOORD3; float alpha : TEXCOORD4; };
float2 turn(float2 v, float a) { float c = cos(a), s = sin(a); return float2(c * v.x - s * v.y, s * v.x + c * v.y); }
float side(float2 a, float2 b, float2 p) { return sign((b.x - a.x) * (p.y - a.y) - (b.y - a.y) * (p.x - a.x)); }
float2 across(float2 a, float2 b) { float2 d = normalize(b - a); return float2(-d.y, d.x); }
float hit(float s, float k) { return exp(-max(t - s, 0.0) * k) * step(s, t); }

Out main(uint v : SV_VertexID, uint n : SV_InstanceID) {
    Cell e = cells[n];
    int i = corner(v);
    float2 p = i == 0 ? e.a.xy : i == 1 ? e.a.zw : i == 2 ? e.b.xy : e.b.zw;
    float4 seed = e.c, info = e.d;
    Out o;
    o.q = square(i);
    o.uv = p / res;
    float2 c = info.xy, pos = p;
    o.tint = 1.0; o.crack = 0.0; o.alpha = 1.0;
    if (mode < 1.0) {
        float sh = 10.0 * hit(S1, 13.0) + 11.0 * hit(S2, 13.0) + 12.0 * hit(S3, 13.0) + 20.0 * hit(S4, 10.0) + 26.0 * hit(T0, 7.0) * step(t, T1);
        float2 shake = float2(sin(t * 97.0), cos(t * 83.0)) * sh * S;
        // Every stroke splits the glass along its line; the gaps widen while the light pushes through.
        float g = 2.4 * S * (1.0 + 1.8 * smoothstep(S4, T0, t)) * (1.0 - smoothstep(T1, T2, t)) * step(t, T2 + 0.05);
        float2 gap = 0.0;
        for (int k = 0; k < 4; k++) {
            float4 l = stroke_line(k);
            gap += across(l.xy, l.zw) * side(l.xy, l.zw, c) * g * (k == 3 ? 1.4 : 1.0) * smoothstep(STARTS[k] + 0.04, STARTS[k] + SD, t);
        }
        // Before it gives way every shard trembles.
        float pre = smoothstep(S4 + 0.1, T0, t) * step(t, T0);
        float2 trem = float2(sin(t * 61.0 + seed.x * 40.0), cos(t * 53.0 + seed.y * 40.0)) * pre * 2.2 * S;
        o.crack = smoothstep(info.z * 1.1 - 0.05, info.z * 1.1 + 0.05, (t - S1) * 1.5) * (1.0 - smoothstep(T2 - 0.2, T2 + 0.2, t));
        // Thrown out toward you, slowing to a float, then the film runs back.
        float f = 0.0, f1 = 1.1 * (1.0 - exp(-(T1 - T0) * 2.4));
        if (t > T0 && t < T1) f = 1.1 * (1.0 - exp(-(t - T0) * 2.4));
        else if (t >= T1 && t < T2) { float r = (T2 - t) / (T2 - T1); f = f1 * r * r * (3.0 - 2.0 * r); }
        float2 dir = length(c - mid) > 1.0 ? normalize(c - mid) : float2(0, -1);
        dir = turn(dir, (seed.w - 0.5) * 0.7);
        float speed = (420.0 + 1100.0 * seed.x) * S;
        float scale = 1.0 + (0.1 + 0.75 * seed.y * seed.y) * f;
        float ang = (seed.z - 0.5) * 5.5 * f;
        pos = c + turn(p - c, ang) * scale + dir * speed * f + float2(0, 160.0 * S) * f * f + gap + shake + trem;
        // Light catching each shard as it turns.
        float spec = pow(max(0.0, sin(ang * 2.3 + seed.w * 6.283)), 8.0) * min(f * 4.0, 1.0);
        o.tint = float4(float3(0.97, 1.0, 1.06) * (1.0 + 1.4 * spec) * (1.0 - 0.18 * min(f * 3.0, 1.0) * seed.y), 1.0);
        o.crack = max(o.crack, min(f * 5.0, 1.0));
    } else {
        // Burns from left to right: the edge glows, the piece rises as an ember and turns to ash.
        float e2 = t - info.w;
        if (e2 > 0.0) {
            float2 drift = float2((40.0 + 150.0 * seed.x) * e2 + 26.0 * sin(e2 * 3.1 + seed.y * 6.283), -(70.0 + 160.0 * seed.z) * e2 - 40.0 * e2 * e2) * S;
            pos = c + turn(p - c, (seed.w - 0.5) * 5.0 * e2) * max(0.0, 1.0 - 0.55 * e2) + drift;
            float3 ember = float3(1.9, 0.75, 0.22), ash = float3(0.35, 0.33, 0.32);
            o.tint = float4(lerp(lerp(1.0, ember, smoothstep(0.0, 0.18, e2)), ash, smoothstep(0.35, 0.9, e2)), 1.0);
            o.alpha = 1.0 - smoothstep(0.45, 1.35, e2);
        } else {
            float k = exp(e2 * 9.0) * step(0.05, t);
            o.tint = float4(lerp(1.0, float3(1.6, 0.85, 0.4), k * 0.6), 1.0);
        }
    }
    o.pos = place(pos);
    return o;
}
