// The light behind the glass: shows through the cracks and fills the screen when it explodes.
float4 main(float4 pos : SV_Position) : SV_Target {
    float2 d = pos.xy - mid; float r = length(d) / res.y; float a = atan2(d.y, d.x);
    float rays = pow(0.5 + 0.5 * sin(a * 13.0 + sin(a * 5.0) * 2.0 + t * 0.5), 6.0) * 0.6 + pow(0.5 + 0.5 * sin(a * 31.0 - t * 0.35), 14.0) * 0.5;
    float neb = fbm(float2(a * 3.0, r * 4.0 - t * 0.4));
    float3 col = float3(0.45, 0.68, 1.0) * (exp(-r * 2.4) * 1.4 + rays * exp(-r * 1.3) * 0.9) * (0.75 + 0.5 * neb) + exp(-r * 8.0) * 1.6;
    return float4(col * light, 1.0);
}
