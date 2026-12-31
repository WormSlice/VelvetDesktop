float ridge(float x){return .115*fbm1(x*1.6+3,4)+.05*fbm1(x*7,3);}
float3 sky(float2 p){ // p.y up from the horizon, 0..1
  float3 c=lerp(float3(.03,.09,.13),float3(.008,.012,.04),ss(0,.75,p.y));
  float2 g=p*float2(90,90),i=floor(g);float2 o=h22(i);float b=h2(i+3.1);
  float tw=.6+.4*sin(T*(.6+b*2)+b*40);
  c+=step(.86,b)*exp(-dot(frac(g)-o,frac(g)-o)*90)*tw*lerp(float3(.7,.85,1),float3(1,.9,.75),o.x)*ss(.03,.3,p.y);
  // Three curtains; each hangs from a slow line and its rays rise from it.
  for(int k=0;k<3;k++){
    float f=k,x=p.x*(1.1+.25*f)+f*4.1;
    float line_y=.2+.13*f+.1*sin(x*1.7+T*.05+f)+.07*sin(x*3.9-T*.07)+.05*(fbm1(x*2.5+T*.06,3)-.5);
    float fold=fbm1(x*5+T*.1+2*fbm1(x*3-T*.05,2),3);
    float ray=.55+.45*ns1(x*34+T*.35+fold*7)+.25*ns1(x*90-T*.4);
    float d=p.y-line_y;
    float body=d>0?exp(-d*(3.4+3*fold)):exp(d*52);
    float up=saturate(d*2.2);
    float3 col=lerp(lerp(float3(.12,1.,.55),float3(.1,.75,.85),up),float3(.55,.2,.85),up*up);
    c+=col*body*ray*(.28+.75*fold*fold*1.6)*(.62-.13*f);
  }
  return c;
}
float4 main(float4 pos:SV_Position,float2 uv:TEXCOORD0):SV_Target{
  float x=uv.x*asp,hz=.74;
  float3 c;
  float up=(hz-uv.y)/hz;
  float m1=ridge(x+8),m2=ridge(x*1.3)*.72;
  if(up>0){
    c=sky(float2(x,up));
    float3 far=float3(.015,.035,.055)+float3(.0,.05,.045)*ss(.1,0,up);
    c=lerp(c,far,ss(-.003,.003,m1-up));
    c=lerp(c,float3(.006,.014,.024),ss(-.003,.003,m2-up));
  }else{
    // Lake: the same sky upside down, broken by small waves.
    float d=-up;
    float w=(ns(float2(x*6,d*90/(1+d*5)-T*.5))-.5)*.05*(d*6+.25);
    float u=d*1.35+w;
    c=sky(float2(x+w*.6,u));
    float s1=ss(-.01,.01,ridge(x+8+w)-u),s2=ss(-.01,.01,ridge((x+w)*1.3)*.72-u);
    c=lerp(c,float3(.012,.03,.045),s1);c=lerp(c,float3(.006,.014,.024),s2);
    c=c*(.72-.3*d)+float3(0,.012,.018);
  }
  c=1-exp(-c*1.55);
  c+=(h2(pos.xy)-.5)/200;
  return float4(c,1);
}
