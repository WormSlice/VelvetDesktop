float4 main(float4 pos:SV_Position,float2 uv:TEXCOORD0):SV_Target{
  float2 p=(uv-.5)*float2(asp,1)*1.15;float t=T*.045;
  float2 m=(M-.5)*.12;
  float2 q=float2(fbm(p*1.1+t+m,4),fbm(p*1.1+float2(5.2,1.3)-t*.8,4));
  float2 r=float2(fbm(p*1.3+2.6*q+float2(1.7,9.2)+t*.7,4),fbm(p*1.3+2.6*q+float2(8.3,2.8)-t*.6,4));
  float f=fbm(p*1.05+2.9*r,5);
  float3 c=lerp(float3(.05,.03,.16),float3(.36,.13,.78),ss(.15,.65,f));
  c=lerp(c,float3(.98,.32,.42),ss(.42,.95,r.x*1.25)*.85);
  c=lerp(c,float3(.12,.5,.95),ss(.45,.95,r.y*1.2)*.8);
  c=lerp(c,float3(1,.76,.5),pow(ss(.5,1,q.x*r.x*2.3),2)*.8);
  // Satin folds: light on the slope of the field.
  float e=.03;float g=fbm(p*1.05+2.9*r+e,5)-f;
  c*=.8+.55*f;c+=saturate(g*3.2)*.34;c-=saturate(-g*2)*.14;
  c=pow(saturate(c),.92);
  c+=(h2(pos.xy)-.5)/140;
  return float4(saturate(c),1);
}
