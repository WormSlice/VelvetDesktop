// Each layer (icon, widget, window, bar, piece of wallpaper) is a grid of cells; every corner falls in on its own
// clock, the side nearer the hole first, so things stretch and wind around it on the way in.
// a: this cell; b: the whole layer; c: seeds; d: start, duration, -, always drawn.
StructuredBuffer<Cell> cells : register(t0);
struct Out { float4 pos : SV_Position; float2 uv : TEXCOORD0; float2 q : TEXCOORD1; float2 size : TEXCOORD2; float3 tint : TEXCOORD3; float alpha : TEXCOORD4; };
Out main(uint v : SV_VertexID, uint n : SV_InstanceID) {
    Cell c0 = cells[n + (uint)first];
    float2 p = lerp(c0.a.xy, c0.a.zw, square(corner(v)));
    Out o;
    o.uv = p / res;
    o.size = c0.b.zw - c0.b.xy;
    o.q = (p - c0.b.xy) / o.size;
    o.tint = 1.0; o.alpha = 1.0;
    float s = c0.d.x, D = c0.d.y;
    if (c0.d.w < 0.5 && t < s - 0.4) { o.pos = float4(-9, -9, 0, 1); return o; }
    float2 c = (c0.b.xy + c0.b.zw) * 0.5;
    float dc = length(c - mid), dv = length(p - mid);
    float lag = 0.5 * D * clamp((dv - dc) / (dc + 60.0 * S), -0.6, 0.6);
    float e = saturate((t - s - lag) / D);
    float2 pos = p;
    // It holds on, shaking, while the pull grows.
    float ant = smoothstep(s - 0.4, s, t) * (1.0 - smoothstep(0.0, 0.2, e));
    pos += (float2(sin(t * 83.0 + c0.c.x * 50.0), cos(t * 71.0 + c0.c.y * 50.0)) * 3.0 + normalize(mid - p + 0.001) * 10.0) * S * ant;
    if (e > 0.0) {
        float ee = e * e * (0.55 + 0.45 * e);
        float2 d = p - mid;
        float rho = lerp(length(d), R * 1.3, ee);
        float th = atan2(d.y, d.x) + (1.0 + 2.4 * c0.c.x) * ee * ee + 0.8 * ee;
        float fy = lerp(1.0, 0.22, smoothstep(0.35, 1.0, e)); // falls into the plane of the disc
        pos = lerp(pos, mid + float2(cos(th), sin(th) * fy) * rho, smoothstep(0.0, 0.15, e));
        o.tint = lerp(1.0, float3(2.2, 0.95, 0.45), smoothstep(0.5, 0.97, e));
        o.alpha = 1.0 - smoothstep(0.86, 1.0, e);
    }
    o.pos = place(pos);
    return o;
}
