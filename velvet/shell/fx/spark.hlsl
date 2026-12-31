float4 main(float4 pos : SV_Position, float2 q : TEXCOORD0, float3 col : TEXCOORD1) : SV_Target { return float4(col * smoothstep(0.5, 0.0, length(q)), 0.0); }
