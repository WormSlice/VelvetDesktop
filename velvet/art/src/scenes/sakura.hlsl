float petal(float2 q,float a){q=turn(q,a);q.x*=1.9;float d=length(q-float2(0,-.1))-.5+.22*q.y;return d;}
float3 night(float2 p,float hz){
  float y=(p.y-hz)/(1-hz);
  float3 c=lerp(float3(.42,.27,.5),float3(.07,.06,.2),ss(0,.85,y));
  float2 m=float2(asp*.7,.77);float d=length(p-m);
  c+=float3(.75,.62,.85)*exp(-d*3.2)*.42;
  float2 g=p*80,i=floor(g);float b=h2(i+2);
  c+=step(.93,b)*exp(-dot(frac(g)-.5,frac(g)-.5)*45)*(.5+.5*sin(T*(1+b)+b*60))*ss(.1,.6,y)*.8;
  float cr=fbm(p*float2(14,14)+3,4);
  c=lerp(c,float3(1,.96,.92)*(.84+.2*cr),ss(.093,.0915,d));
  float cl=fbm(float2(p.x*1.4+T*.008,p.y*6),4);
  c=lerp(c,float3(.62,.45,.66),ss(.5,.85,cl)*.38*ss(1.1,.2,y));
  float h1_=hz+.03+.09*fbm1(p.x*2.1+4,4),h2_=hz+.01+.055*fbm1(p.x*3.7+11,4);
  c=lerp(c,float3(.25,.18,.38),ss(-PX,PX,h1_-p.y));
  c=lerp(c,float3(.13,.1,.26),ss(-PX,PX,h2_-p.y));
  return c;
}
float4 main(float4 pos:SV_Position,float2 uv:TEXCOORD0):SV_Target{
  float2 p=float2(uv.x*asp,1-uv.y);float hz=.27;
  float3 c;
  if(p.y>hz)c=night(p,hz);
  else{
    float d=hz-p.y,z=1/(d*4+.1);
    float w=ns(float2(p.x*5*z*.4,z*9-T*.55))-.5+.5*(ns(float2(p.x*30,d*150-T))-.5);
    float2 r=float2(p.x+w*.02,hz+d*1.35+w*.05*(.3+d*3));
    c=night(r,hz)*float3(.6,.56,.7);
    c=lerp(c,float3(.06,.05,.17),ss(0,.3,d)*.55);
    float gl=exp(-pow((p.x-asp*.7)/(.035+d*.18),2))*ss(.02,.42,w);
    c+=float3(1,.86,.92)*gl*.65;
  }
  // The tree, painted once; the wind only moves the picture, more at the tips.
  float2 q=uv;float far=saturate(length((uv-float2(.02,.95))*float2(1,1))-.25);
  q.x+=far*far*.010*sin(T*.7+uv.y*5+uv.x*3)+far*.0018*sin(T*2.3+uv.x*31+uv.y*17);
  q.y+=far*far*.005*sin(T*.9+uv.x*6);
  float4 t=tex.SampleLevel(S,q,0);
  c=c*(1-t.a)+t.rgb*(.97+.05*sin(T*.7+uv.y*5));
  // Petals in three depths; close ones are bigger and out of focus.
  for(int l=0;l<3;l++){
    float s=lerp(15,5.5,l/2.);
    float2 v=float2(.055,.05)*(1+.5*l);
    float2 g=(p+float2(-v.x*T,v.y*T)+float2(.025*sin(T*.5+p.y*4+l),0))*s;
    float2 i=floor(g);float b=h2(i+l*19);
    if(b>.62){
      float2 o=.25+.5*h22(i+l*5);
      float2 k=(frac(g)-o)/(l==2?.2:.17);
      k.y*=1.25+.75*sin(T*(1+b)+b*20);
      float e=petal(k,b*30+T*(.5+b));
      float bl=l==2?.34:.12;
      c=lerp(c,lerp(float3(1,.72,.84),float3(1,.9,.95),h2(i+7)),ss(bl,-bl,e)*(l==2?.62:.9));
    }
  }
  c*=1-.2*pow(length(uv-.5)*1.3,3);
  c+=(h2(pos.xy)-.5)/200;
  return float4(saturate(c),1);
}
