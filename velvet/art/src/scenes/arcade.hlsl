float mtn(float x){float s=abs(x);return (.03+.15*ss(.12,1.1,s))*(.35+1.1*fbm1(x*5+20,4));}
float4 main(float4 pos:SV_Position,float2 uv:TEXCOORD0):SV_Target{
  float hz=.605;float2 p=float2((uv.x-.5)*asp,hz-uv.y);
  float3 c;
  if(p.y>0){
    c=lerp(float3(.62,.08,.5),float3(.05,.015,.13),ss(0,.36,p.y));
    float2 g=p*70,i=floor(g);float2 o=h22(i);float b=h2(i+9);
    c+=step(.9,b)*exp(-dot(frac(g)-o,frac(g)-o)*70)*(.5+.5*sin(T*2*b+b*50))*ss(.1,.4,p.y);
    float2 s=p-float2(0,.215);float r=length(s)/.235;
    float k=saturate(.5-s.y/.47);
    float3 sun=lerp(float3(1,.9,.36),float3(1,.16,.5),ss(.1,.9,k));
    float st=frac(k*11-T*.22),gap=ss(.42,1.02,k)*.62;
    float cut=k>.4?ss(gap-.03,gap+.03,st):1;
    c+=float3(1,.22,.5)*exp(-max(r-1,0)*3.4)*.5;
    c=lerp(c,sun,ss(1.004,.996,r)*cut);
    float h=mtn(p.x),h2_=mtn(p.x*1.6+9)*.55;
    float am=ss(-PX,PX,h-p.y);
    float3 mc=lerp(float3(.05,.012,.13),float3(.2,.04,.3),ss(h,0,p.y));
    // Wire on the slopes.
    float wx=abs(frac(p.x*22)-.5),wy=abs(frac(p.y*46)-.5);
    mc+=float3(.5,.12,.75)*(ss(.44,.5,wx)+ss(.42,.5,wy))*.35;
    c=lerp(c,mc,am);
    c+=float3(.55,.75,1)*exp(-abs(p.y-h)*420)*.95;
  }else{
    float d=-p.y,z=.115/d;
    float2 q=float2(p.x*z*5.2,z*5.2+T*.62);
    float2 w=float2(z*z*.5,z*z*.5)*PX*26+.022;
    float2 l=abs(frac(q+.5)-.5);
    float2 aa=fwidth(q)+.0001;
    float gx=ss(.03+aa.x,.0,l.x),gy=ss(.03+aa.y,.0,l.y);
    float fade=exp(-z*.16);
    float3 grid=float3(1.,.2,.85)*(gx+gy)*fade+float3(.5,.1,.7)*(exp(-l.x*9)+exp(-l.y*9))*.22*fade;
    c=lerp(float3(.035,.008,.09),float3(.34,.04,.36),exp(-d*9));
    c+=grid;
    c+=float3(1,.35,.45)*exp(-pow(p.x/(.1+d*.9),2))*exp(-d*5)*.55;
  }
  c+=float3(1,.4,.85)*exp(-abs(p.y)*55)*.55;
  c*=.965+.035*sin(uv.y*R.y*1.57);
  c*=1-.35*pow(length((uv-.5)*float2(1.05,1.1))*1.3,3);
  c+=(h2(pos.xy)-.5)/180;
  return float4(saturate(c),1);
}
