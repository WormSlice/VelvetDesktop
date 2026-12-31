// Sparks off the blades and glass dust from the explosion: no buffers, everything comes from the vertex id.
struct Out { float4 pos : SV_Position; float2 q : TEXCOORD0; float3 col : TEXCOORD1; };
float h(float n) { return frac(sin(n * 127.1 + 311.7) * 43758.5453); }
Out main(uint v : SV_VertexID) {
    int i = v / 6;
    float2 pos; float age, life, size; float3 col;
    if (i < 2400) {
        int k = i / 600; float j = float(i % 600) + float(k) * 613.0;
        float4 l = stroke_line(k);
        float u = h(j * 1.31);
        age = t - (STARTS[k] + u * SD);
        life = 0.35 + 0.85 * h(j * 2.17);
        float2 dir = normalize(l.zw - l.xy), n = float2(-dir.y, dir.x);
        float2 vel = (n * (h(j * 3.71) < 0.5 ? -1.0 : 1.0) * (150.0 + 950.0 * h(j * 4.33)) + dir * (250.0 + 900.0 * h(j * 5.97))) * S * (k == 3 ? 1.4 : 1.0);
        pos = lerp(l.xy, l.zw, u) + vel * age + float2(0.0, 1300.0 * S) * age * age;
        col = lerp(float3(1.0, 1.0, 1.0), float3(1.0, 0.55, 0.18), saturate(age / life * 1.4)) * 1.6;
        size = (1.5 + 3.0 * h(j * 6.13)) * S;
    } else {
        float j = float(i - 2400);
        age = t - T0 - h(j * 1.77) * 0.12;
        life = 0.9 + 1.0 * h(j * 2.93);
        float2 o = mid + (float2(h(j * 3.11), h(j * 4.79)) - 0.5) * res * 0.7;
        float2 d = normalize(o - mid + 0.001);
        pos = o + d * (300.0 + 1700.0 * h(j * 5.37)) * S * age * (1.0 - 0.3 * age) + float2(0.0, 260.0 * S) * age * age;
        col = float3(0.75, 0.9, 1.0) * (1.0 + 1.5 * h(j * 7.1));
        size = (1.0 + 3.5 * h(j * 6.71)) * S;
    }
    bool alive = age >= 0.0 && age <= life;
    float k2 = alive ? 1.0 - age / life : 0.0;
    Out o2;
    o2.q = square(corner(v)) - 0.5;
    o2.pos = alive ? place(pos + o2.q * max(size * (0.4 + 0.6 * k2), 1.0)) : float4(-9, -9, 0, 1);
    o2.col = col * k2;
    return o2;
}
