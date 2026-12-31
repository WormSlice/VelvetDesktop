float3 sky(float2 p){ // y up from the horizon
  float y=saturate(p.y);
  float3 c=lerp(float3(1.,.56,.32),float3(.86,.34,.42),ss(0,.22,y));
  c=lerp(c,float3(.36,.2,.46),ss(.12,.5,y));c=lerp(c,float3(.09,.09,.26),ss(.4,1,y));
  float2 s=float2(p.x,(p.y-.13)*.56);float d=length(s);
  c+=float3(1,.55,.25)*exp(-d*3.2)*.75+float3(1,.8,.5)*exp(-d*13)*.6;
  float cl=fbm(float2(p.x*1.5+T*.008,p.y*7+T*.004)+fbm(p*3+T*.01,3),5);
  float band=ss(.46,.8,cl)*ss(.03,.16,y)*ss(.95,.3,y);
  float3 lit=lerp(float3(1.,.62,.42),float3(.42,.22,.42),ss(.05,.5,y)+.35*(1-exp(-d*1.6)));
  c=lerp(c,lit,band*.75);
  c=lerp(c,lerp(float3(1.15,.74,.4),float3(1.3,1.2,.95),ss(-.06,.03,s.y)),ss(.0625,.060,d));
  return c;
}
float wave(float2 q){return fbm(q+float2(T*.12,T*.35),3)+.5*ns(q*2.7+float2(-T*.5,T*.6));}
float4 main(float4 pos:SV_Position,float2 uv:TEXCOORD0):SV_Target{
  float hz=.56;float2 p=float2((uv.x-.5)*asp,(hz-uv.y)/hz);
  float3 c;
  if(p.y>0)c=sky(p);
  else{
    float d=(uv.y-hz)/(1-hz);float z=1/(d*.96+.035);
    float2 q=float2(p.x*z*1.7,z*3.2);
    float e=.05,h=wave(q);
    float2 g=float2(wave(q+float2(e,0))-h,wave(q+float2(0,e))-h)/e;
    float fl=saturate(d*3+.15);
    float2 r=float2(p.x+g.x*.05*fl,d*.9+g.y*.075*fl+.01);
    r.y=abs(r.y);
    c=sky(r)*float3(.72,.62,.74);
    float fr=saturate(.25+.75*pow(1-d,2.5)+g.y*.12);
    c=lerp(float3(.07,.08,.2),c,fr);
    // Sun's path on the water.
    float w=.05+d*.22;
    float gl=exp(-pow(p.x/w,2))*ss(.52,.95,h*.8+.35*ns(q*5+T));
    c+=float3(1,.68,.38)*gl*(1.15-.55*d);
    c+=float3(1,.75,.55)*ss(1.02,1.2,h)*.18*d;
  }
  c=c/(1+.12*c)*1.05;
  c+=(h2(pos.xy)-.5)/220;
  return float4(saturate(c),1);
}
