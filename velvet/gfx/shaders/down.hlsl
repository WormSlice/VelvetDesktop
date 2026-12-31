// Jimenez's 13-tap half-size filter.
Texture2D t:register(t0);SamplerState s:register(s0);cbuffer C:register(b0){float2 px;};
float3 g(float2 u,float x,float y){return t.SampleLevel(s,u+px*float2(x,y),0).rgb;}
float4 main(float4 p:SV_Position,float2 u:TEXCOORD0):SV_Target{
  float3 c=(g(u,-1,-1)+g(u,1,-1)+g(u,-1,1)+g(u,1,1)+g(u,0,0))*.125+(g(u,0,-2)+g(u,-2,0)+g(u,2,0)+g(u,0,2))*.0625+(g(u,-2,-2)+g(u,2,-2)+g(u,-2,2)+g(u,2,2))*.03125;
  return float4(c,1);
}
