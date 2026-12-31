Texture2D cap : register(t0);  // the screen as it was
Texture2D wall : register(t1); // the wallpaper alone
Texture2D own : register(t2);  // this window, drawn on its own
Texture2D<float> gone : register(t3); // when each place loses what covered it, 0..1 = 0..20 s
float3 under(float2 uv) { return hasWall > 0.5 ? wall.SampleLevel(smp, uv, 0).rgb : cap.SampleLevel(smp, uv, 0).rgb * 0.15; }
float4 main(float4 pos : SV_Position, float2 uv : TEXCOORD0, float2 q : TEXCOORD1, float2 size : TEXCOORD2, float3 tint : TEXCOORD3, float alpha : TEXCOORD4) : SV_Target {
    float3 col; float a = 1.0;
    if (kind == 1.0) {
        float g = gone.Load(int3(min(uv, 0.99999) * res, 0)) * 20.0;
        col = lerp(cap.Sample(smp, uv).rgb, under(uv), smoothstep(g, g + 0.12, t));
    } else if (kind == 0.0) {
        col = cap.Sample(smp, uv).rgb;
        // Icons and widgets: only what differs from the wallpaper (the icon, not the square around it).
        if (mask > 0.5 && hasWall > 0.5) a = smoothstep(0.06, 0.2, length(col - under(uv)));
    } else {
        col = own.Sample(smp, q).rgb;
        float2 px = q * size, m = min(px, size - px); float rr = 8.0 * S;
        if (m.x < rr && m.y < rr) a *= 1.0 - smoothstep(rr - 1.0, rr + 0.5, length(rr - m));
    }
    a *= alpha;
    return float4(col * tint * a, a);
}
