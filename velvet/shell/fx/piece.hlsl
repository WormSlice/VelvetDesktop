Texture2D cap : register(t0);
float4 main(float4 pos : SV_Position, float2 uv : TEXCOORD0, float2 q : TEXCOORD1, float4 tint : TEXCOORD2, float crack : TEXCOORD3, float alpha : TEXCOORD4) : SV_Target {
    // Chromatic split on every hit.
    float2 dir = (uv - 0.5) * ab;
    float3 col = float3(cap.Sample(smp, uv + dir).r, cap.Sample(smp, uv).g, cap.Sample(smp, uv - dir).b);
    float l = dot(col, float3(0.299, 0.587, 0.114));
    col = lerp(col, l, dim * 0.6) * (1.0 - dim * 0.35) * tint.rgb;
    // Cracks: lines of light where the glass broke.
    float2 fw = max(fwidth(q), 1e-5);
    float d = min(min(q.x, 1.0 - q.x) / fw.x, min(q.y, 1.0 - q.y) / fw.y);
    float edge = 1.0 - smoothstep(0.0, 1.4 * max(S, 1.0), d);
    float halo = exp(-d / (3.0 * max(S, 1.0)));
    float3 lit = float3(0.85, 0.94, 1.0);
    col = lerp(col, lit, edge * crack * min(glow, 1.0) * 0.9) + lit * halo * crack * max(glow - 1.0, 0.0) * 0.45;
    return float4(col * alpha, alpha);
}
