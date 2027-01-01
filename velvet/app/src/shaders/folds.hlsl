// The map of a part of the sheet: its height, and how far inside the sheet each place is.
float2 main(float4 pos:SV_Position,float2 uv:TEXCOORD0):SV_Target{
  float2 p=at+(uv-.5)*float2(asp,1)*zoom;
  return saturate(float2(height(p)*2.5,inside(sheet(p).xy)*2+.5));
}
