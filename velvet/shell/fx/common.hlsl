// Shared by the screen animations. Same numbers as `Frame` in fx.rs.
cbuffer C : register(b0) {
    float2 res; float2 mid;
    float t, S, mode, ab;
    float dim, glow, light, flash;
    float glint, R, disk, stars;
    float ret, maxr, spark, hasWall;
    float kind, mask, first, pad;
};
SamplerState smp : register(s0);
static const float S1 = 0.40, S2 = 0.78, S3 = 1.16, S4 = 1.55, SD = 0.13, T0 = 2.05, T1 = 3.25, T2 = 4.45;
static const float STARTS[4] = { S1, S2, S3, S4 };

float hash(float2 p) { return frac(sin(dot(p, float2(127.1, 311.7))) * 43758.5453); }
float noise(float2 p) {
    float2 i = floor(p), f = frac(p); f = f * f * (3.0 - 2.0 * f);
    return lerp(lerp(hash(i), hash(i + float2(1, 0)), f.x), lerp(hash(i + float2(0, 1)), hash(i + float2(1, 1)), f.x), f.y);
}
float fbm(float2 p) { float v = 0.0, a = 0.5; for (int i = 0; i < 5; i++) { v += a * noise(p); p *= 2.03; a *= 0.5; } return v; }
// The four strokes of the sword: two diagonals, across and down.
float4 stroke_line(int k) {
    return k == 0 ? float4(0, 0, res) : k == 1 ? float4(res.x, 0, 0, res.y) : k == 2 ? float4(0, mid.y, res.x, mid.y) : float4(mid.x, 0, mid.x, res.y);
}
float4 place(float2 p) { return float4(p.x / res.x * 2.0 - 1.0, 1.0 - p.y / res.y * 2.0, 0.0, 1.0); }
int corner(uint v) { uint k = v % 6; return k == 0 ? 0 : k == 1 ? 1 : k == 2 ? 2 : k == 3 ? 0 : k == 4 ? 2 : 3; }
float2 square(int i) { return i == 0 ? float2(0, 0) : i == 1 ? float2(1, 0) : i == 2 ? float2(1, 1) : float2(0, 1); }
struct Cell { float4 a, b, c, d; };
