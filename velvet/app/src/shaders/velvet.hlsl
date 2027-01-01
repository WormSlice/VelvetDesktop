// Hairs: long one way, thin the other, and never finer than a pixel.
float hairs(float2 q,float2x2 m){
  float2 f=mul(m,q);float px=zoom/R.y;
  float a=saturate(1.5-900*px),b=saturate(1.5-2100*px);
  return .5+(ns(f*float2(900,190))-.5)*.75*a+(ns(f*float2(2100,420)+5)-.5)*.55*b+(ns(f*float2(330,120)+2)-.5)*.35;
}
// The heights come from the map, where one is 0.4; the second number is how far inside the sheet a place is.
float2 seen(float2 p){float2 m=map.SampleLevel(S,(p-area.xy)/(float2(asp,1)*area.z)+.5,0);return float2(m.x*.4,(m.y-.5)*.5);}
float high_at(float2 p){return seen(p).x;}
// From near its dots would show: a softer reading, of sixteen of them with four looks.
float soft_at(float2 p){
  float2 u=((p-area.xy)/(float2(asp,1)*area.z)+.5)*dots-.5,i=floor(u),f=u-i,f2=f*f,f3=f2*f;
  float2 w0=(1-f)*(1-f)*(1-f)/6,w1=(4-6*f2+3*f3)/6,w3=f3/6,w2=1-w0-w1-w3,a=w0+w1,b=w2+w3;
  float2 c=(i-.5+w1/a)/dots,d=(i+1.5+w3/b)/dots;
  c+=.5/dots;d+=.5/dots;
  return .4*(a.y*(a.x*map.SampleLevel(S,c,0).x+b.x*map.SampleLevel(S,float2(d.x,c.y),0).x)+b.y*(a.x*map.SampleLevel(S,float2(c.x,d.y),0).x+b.x*map.SampleLevel(S,d,0).x));
}
float sheen(float nh,float nl,float nv,float a){
  float s=sqrt(saturate(1-nh*nh));
  return (2+1/a)*pow(max(s,1e-3),1/a)*.159/(4*(nl+nv-nl*nv)+.02);
}
float4 main(float4 pos:SV_Position,float2 uv:TEXCOORD0):SV_Target{
  float2 p=(uv-.5)*float2(asp,1);
  float sr,cr;sincos(roll,sr,cr);p=float2(cr*p.x-sr*p.y,sr*p.x+cr*p.y);
  const float F=1.7;
  float st,ct;sincos(tilt,st,ct);
  float3 cam=float3(at,0)+zoom*F*float3(0,st,ct);
  float3 d=normalize(float3(p.x,ct*p.y-st*F,-ct*F-st*p.y));
  float s=cam.z/-d.z;
  // Seen from the side, the folds hide one another.
  [branch]if(tilt>.02){
    float a=(cam.z-.15)/-d.z,b=cam.z/-d.z,k=(b-a)/18;s=a;
    [loop]for(int i=0;i<18;i++){float3 g=cam+d*s;if(high_at(g.xy)>g.z)break;s+=k;}
    float l=s-k,u=s;
    [unroll]for(int j=0;j<5;j++){float m=.5*(l+u);float3 g=cam+d*m;if(high_at(g.xy)>g.z)u=m;else l=m;}
    s=.5*(l+u);
  }
  float2 g=cam.xy+d.xy*s;
  float3 q=sheet(g);
  float in0=inside(q.xy),px=zoom/R.y;
  float alpha=saturate(in0/(px*1.2)*(1-.6*q.z)+.5);
  // Its shadow on what is behind: wide, as it is already far from it.
  float shade=0;
  if(pull>0&&alpha<1){
    float2 o=float2(-.035,.055)*(1+1.5*pull);
    [unroll]for(int i=0;i<5;i++)shade+=smoothstep(-.16,.10,seen(g-o*(.4+.35*i)).y);
    shade=shade*.2*.62;
  }
  if(alpha<=0)return float4(0,0,0,shade);

  // From the front there is a dot for each pixel.
  float h,hx,hy,e=px;
  [branch]if(area.z==zoom){
    h=high_at(g);hx=high_at(g+float2(e,0))-high_at(g-float2(e,0));hy=high_at(g+float2(0,e))-high_at(g-float2(0,e));
  }else{
    e=max(px*1.3,.0011);
    h=soft_at(g);hx=soft_at(g+float2(e,0))-soft_at(g-float2(e,0));hy=soft_at(g+float2(0,e))-soft_at(g-float2(0,e));
  }
  float3 n=normalize(float3(-hx,-hy,2*e));
  // The pile: short hairs brushed one way, seen only from near.
  float near=smoothstep(.9,.18,zoom);
  float2 comb=q.xy+.0016*float2(ns(q.xy*90),ns(q.xy*90+40));
  float pile=(hairs(comb,rot)+hairs(comb*1.13+3,float2x2(.96,.28,-.28,.96)))*.5;
  float3 n0=n;
  n=normalize(n+float3(pile-.5,hairs(comb*.9+9,float2x2(.5,.87,-.87,.5))-.5,0)*lerp(.10,.34,near));
  float3 v=-d;
  float nv=saturate(dot(n,v))+.03;

  float la=from*6.2832;
  float3 l0=normalize(float3(cos(la),sin(la),high));
  // Shadows along the main light.
  float lit=1;
  {float2 o=l0.xy/length(l0.xy);float rise=l0.z/length(l0.xy);float t=.010;
   [loop]for(int i=0;i<9;i++){float over=high_at(g+o*t)-h-rise*t;lit=min(lit,1-saturate(over/(t*.62+.010)));t*=1.48;}}
  float3 deep=float3(.105,.0016,.012),shine=float3(1.0,.060,.098);
  float3 col=0;
  float nl=saturate(dot(n,l0));
  float3 hv=normalize(l0+v);
  // The light is a pool, not a sun.
  float pool=exp(-dot(g-at-l0.xy*.22*zoom,g-at-l0.xy*.22*zoom)/(lerp(.34,.17,saturate(zoom*1.2-.2))*zoom*zoom));
  float gl=(.82+.36*pile*near+.18*(1-near));
  col+=(deep*nl*2.6+shine*sheen(saturate(dot(n,hv)),nl,nv,.42)*nl*3.0)*lerp(.06,1,lit*lit*(3-2*lit))*gl*lerp(.07,1.75,pool);
  // A cold one behind, only for the edges.
  float3 l1=normalize(float3(-cos(la)*.9,-sin(la)*.8-.3,.30));
  float n1=saturate(dot(n,l1));
  col+=float3(.50,.10,.30)*sheen(saturate(dot(n,normalize(l1+v))),n1,nv,.30)*n1*.95*gl;
  // Valleys are dark.
  float low=saturate(h/.085);
  col*=lerp(.10,1,low*low*(3-2*low));
  col+=deep*(.10+.25*low)*(.3+.7*pool);
  // The line of light that crosses the name.
  float ray=exp(-pow((g.x+g.y*.45-glint*1.35)/.10,2));
  col+=shine*ray*pow(1-saturate(n.z),.8)*2.2*lit;
  col*=light;
  // Gathered cloth goes dark inside; the hem catches the light.
  col*=1-.35*q.z;
  col+=shine*.35*light*exp(-in0*150)*step(.001,pull);
  // To the screen, with grain so that the darks do not band.
  col=col*(2.51*col+.03)/(col*(2.43*col+.59)+.14);
  col=pow(saturate(col),1/2.2);
  col+=(h2(pos.xy+frac(T)*61)-.5)*.022;
  return float4(saturate(col)*alpha,alpha+(1-alpha)*shade);
}
