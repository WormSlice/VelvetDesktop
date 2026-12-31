float dune(float x,int k){float f=k;return .16*sin(x*(1.05+.33*f)+f*2.3)+.07*sin(x*(2.3+.4*f)+f*5.1+.6*sin(x*.9+f))+.02*fbm1(x*3+f*9,3);}
float4 main(float4 pos:SV_Position,float2 uv:TEXCOORD0):SV_Target{
  float2 p=float2((uv.x-.5)*asp,1-uv.y);
  float2 sun=float2(-.32,.53);float d=length(p-sun);
  float3 c=lerp(float3(1.,.78,.55),float3(.93,.56,.5),ss(.42,.7,p.y));
  c=lerp(c,float3(.42,.4,.66),ss(.58,1.02,p.y));
  c+=float3(1,.66,.34)*exp(-d*3)*.5;
  float cl=fbm(float2(p.x*1.1+T*.006,p.y*9),4);
  c=lerp(c,float3(1,.72,.6),ss(.5,.85,cl)*.34*ss(.56,.8,p.y));
  c=lerp(c,float3(1,.96,.82),ss(.083,.079,d));
  c+=float3(1,.9,.6)*exp(-d*12)*.45;
  for(int k=0;k<5;k++){
    float f=k/4.,x=p.x+k*1.9+T*.0016*k;
    float base=lerp(.5,.1,f)+dune(x,k)*lerp(.32,.95,f);
    float a=ss(-PX,PX,base-p.y);
    if(a<=0)continue;
    float e=.01,slope=(dune(x+e,k)-dune(x-e,k))/(2*e);
    float depth=(base-p.y);
    // Ripples follow the slope and get finer with distance.
    float fr=lerp(150,46,f);
    float warp=fbm(float2(x*3,p.y*3),3);
    float rip=sin((p.y*1.7+x*slope*.55+warp*.16)*fr+T*.1)*.5+.5;
    // The side that faces the sun is lit, the other falls into shade right at the crest.
    float lit=ss(.16,-.2,slope*(1+.7*f)+.1*(warp-.5));
    float3 warm=lerp(float3(.95,.65,.47),float3(.93,.5,.26),f),cold=lerp(float3(.72,.5,.52),float3(.42,.2,.23),f);
    float3 s=lerp(cold,warm,lit);
    s*=.93+.1*rip*lerp(.4,1,f)*(.4+.6*lit);
    s+=float3(1,.75,.45)*exp(-depth*32)*lit*.3;
    s=lerp(s,float3(1,.76,.56),(1-f)*.42*exp(-depth*2));
    // Sand blown off the crest.
    c=lerp(c,s,a);
    float blow=ss(.05,0,p.y-base)*step(base,p.y)*ns(float2(x*9-T*1.4,p.y*70))*.0;
    c+=blow;
  }
  float dust=fbm(float2(p.x*2.2-T*.13,p.y*8+T*.02),4);
  c=lerp(c,float3(1,.8,.6),ss(.55,.9,dust)*.16*ss(.62,.25,p.y));
  c+=(h2(pos.xy)-.5)/200+(h2(pos.xy*.5+7)-.5)*.012*ss(.5,.2,p.y);
  return float4(saturate(c),1);
}
