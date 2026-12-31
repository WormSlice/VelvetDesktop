// Puts the wallpaper on the screen: framing, the user's adjustments and the change from one to the next.
cbuffer C:register(b0){
  float4 map;    // new picture: scale, offset
  float4 tune;   // brightness, contrast, saturation, hue
  float4 step;   // progress of the change 0..1, aspect, centre of the change
  float4 bars;   // colour outside of the picture, blur level
};
Texture2D now:register(t0);Texture2D old:register(t1);SamplerState s:register(s0);
float3 hue(float3 c,float t){
  if(t==0)return c;
  const float3 k=.57735;float a=t*6.28318,ca=cos(a);return c*ca+cross(k,c)*sin(a)+k*dot(k,c)*(1-ca);
}
float3 look(float2 uv){
  float2 q=uv*map.xy+map.zw;
  float3 c;
  if(bars.w>0){ // soft: a small disc of samples
    float r=bars.w;c=0;float n=0;
    for(int i=0;i<28;i++){float a=i*2.399963,d=sqrt((i+.5)/28)*r;float2 o=float2(cos(a)/step.y,sin(a))*d;float w=1-d/r*.6;c+=now.SampleLevel(s,q+o*map.xy,0).rgb*w;n+=w;}
    c/=n;
  }else c=now.SampleLevel(s,q,0).rgb;
  float2 e=step.yy>0?abs(q-.5):0;
  if(max(e.x,e.y)>.5005)c=bars.rgb;
  c=hue(c,tune.w);float l=dot(c,float3(.299,.587,.114));c=lerp(l,c,1+tune.z);
  c=(c-.5)*(1+tune.y)+.5;c=tune.x<0?c*(1+tune.x):c+(1-c)*tune.x;
  return saturate(c);
}
float4 main(float4 p:SV_Position,float2 uv:TEXCOORD0):SV_Target{
  float t=step.x;if(t>=1)return float4(look(uv),1);
  // The new one opens from the pointer like a drop, pushing the old one at the edge.
  float2 d=(uv-step.zw)*float2(step.y,1);float far=length(max(step.zw,1-step.zw)*float2(step.y,1));
  float r=t*(far+.35),e=length(d)-r;float k=smoothstep(.0,-.30,e);
  float2 push=normalize(d+1e-5)*float2(1/step.y,1)*exp(-e*e*90)*.045*(1-t);
  float3 a=old.SampleLevel(s,uv-push,0).rgb,b=look(uv-push*.6);
  float3 c=lerp(a,b,k);c+=exp(-e*e*700)*.10*(1-t);
  return float4(saturate(c),1);
}
