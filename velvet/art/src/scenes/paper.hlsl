float hill(float x,int k){float f=k;return .075*sin(x*(1.3+.24*f)+f*1.9+T*.012*(f+1))+.04*sin(x*(2.7-.2*f)+f*4.3)+.012*sin(x*6.1+f*2);}
float puff(float2 p,float2 c,float s){
  p=(p-c)/s;float d=length((p-float2(-.55,.02))*float2(1,1.15))-.3;
  d=min(d,length(p-float2(-.12,.16))-.4);d=min(d,length(p-float2(.36,.07))-.33);d=min(d,length((p-float2(.78,-.04))*float2(1,1.2))-.2);
  float2 b=abs(p-float2(.08,-.14))-float2(.72,.12);d=min(d,length(max(b,0))-.08);
  return d*s;
}
float4 main(float4 pos:SV_Position,float2 uv:TEXCOORD0):SV_Target{
  float2 p=float2(uv.x*asp,1-uv.y);
  float2 px=p*float2(1,1);
  // Fibres: the same sheet of paper everywhere, only the dye changes.
  float grain=(fbm(p*240,2)-.45)*.075+(ns(float2(p.x*900,p.y*60))-.5)*.02;
  float3 c=lerp(float3(.97,.87,.72),float3(.68,.83,.84),ss(.45,.98,p.y));
  float2 sun=float2(asp*.62,.67);float ds=length(p-sun);
  for(int r=2;r>=0;r--){float R0=.085+.055*r;float e=ds-R0;c=lerp(c*(1-.10*ss(.02,0,length(p-sun-float2(.004,-.008))-R0)),r==0?float3(.97,.62,.36):lerp(c,float3(1,.86,.62),.42),ss(PX,-PX,e));}
  float3 cs[3]={float3(asp*.16,.86,.12),float3(asp*.84,.8,.1),float3(asp*.45,.92,.075)};
  for(int i=0;i<3;i++){
    float w=asp+.5;float2 o=float2(frac((cs[i].x+.25+T*.0035*(i+1))/w)*w-.25,cs[i].y);
    float sh=puff(p-float2(.006,-.012),o,cs[i].z),d=puff(p,o,cs[i].z);
    c*=1-.2*ss(.016,-.006,sh);
    c=lerp(c,float3(.99,.97,.92)+grain*.5,ss(PX,-PX,d));
  }
  float3 dye[7]={float3(.71,.84,.82),float3(.55,.75,.71),float3(.9,.74,.53),float3(.38,.62,.57),float3(.83,.55,.38),float3(.2,.45,.42),float3(.09,.28,.29)};
  for(int k=0;k<7;k++){
    float base=.56-.082*k,x=p.x+k*2.7;
    float h=base+hill(x,k),d=h-p.y;
    float hs=base+hill(x-.012,k)+.02;
    c*=1-.34*ss(.034,0,p.y-hs+.008)*step(d,0);       // shadow on the sheet behind
    float a=ss(-PX,PX,d);
    float3 s=dye[k]*(1.02+grain*1.4);
    s+=.16*ss(.006,.0,d)+.05*ss(.03,0,d);             // cut edge catches the light
    s*=.9+.1*ss(.0,.22,d);
    c=lerp(c,s,a);
  }
  c+=grain*.25;
  c*=1-.16*pow(length(uv-.5)*1.3,3);
  return float4(saturate(c),1);
}
