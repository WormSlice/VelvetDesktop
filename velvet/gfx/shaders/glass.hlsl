// Liquid Glass. Optics ported to HLSL from liquid-rust (https://github.com/al1h3n/liquid-rust),
// Copyright (c) 2026 al1h3n, MIT License: see licenses/liquid-rust-MIT.txt.
cbuffer C:register(b0){
  float4 box;       // this texture's place on the backdrop, px
  float2 screen;float pt;float levels;
  float4 optics;    // refraction, dispersion, frost px, bevel depth px
  float4 lighting;  // splay, specular, rim, rim shade
  float4 edge;      // hairline, outer burn, dim, lightness of what is behind
  float4 shade;     // shadow offset px, sigma px, opacity, union radius px
  float4 tone_a;    // lift, luminance, luminance mix, lighten
  float4 tone_b;    // darken to, darken, shape count, press glow
  float4 tint;      // OKLab, strength
  float4 veil;      // how wide each edge fades: left, top, right, bottom px; 0 = this is glass
  float4 centre[8]; // centre, half size
  float4 corner[8]; // extent, exponent
};
Texture2D src:register(t0);Texture2D pyr:register(t1);SamplerState samp:register(s0);
static const float ETA=1.5;static const float2 LIGHT=float2(-.5547,-.832);

float3 rrect(float2 p,float2 h,float r,float n,float soft){
  float2 sg=float2(p.x>=0?1:-1,p.y>=0?1:-1),w=abs(p)-(h-r);float g=max(w.x,w.y);
  if(g>0){
    float2 q=max(w,1e-7);
    if(n==2){float l=length(q);return float3(l-r,sg*q/l);}
    float l=pow(pow(q.x,n)+pow(q.y,n),1/n);float2 gr=pow(q/l,n-1);float gl=length(gr);
    return float3((l-r)/gl,sg*gr/gl);
  }
  float2 e=exp((w-g)/max(soft,1e-3));return float3(g-r,sg*normalize(e));
}
float3 field(float2 p){
  int n=(int)tone_b.z;float soft=optics.w*.35;
  float3 a=rrect(p-centre[0].xy,centre[0].zw,corner[0].x,corner[0].y,soft);
  [loop] for(int i=1;i<n;i++){
    float3 b=rrect(p-centre[i].xy,centre[i].zw,corner[i].x,corner[i].y,soft);
    float k=shade.w,h=k>0?max(k-abs(a.x-b.x),0):0,m=k>0?.5*h/k:0,w=a.x<b.x?m:1-m;
    a=float3(min(a.x,b.x)-(k>0?.25*h*h/k:0),lerp(a.yz,b.yz,w));
  }
  return a;
}
float phi(float x,float s){float c=clamp(x/(max(s,1e-3)*1.4142135),-4,4);return .5+.5*tanh(c*(1.1283792+.1003*c*c));}
float cover(float d){return saturate(.5-d);}
float lum(float3 c){return dot(c,float3(.3,.59,.11));}
float3 set_lum(float3 c,float l){
  float3 x=c+l-lum(c);float lx=lum(x),lo=min(min(x.r,x.g),x.b),hi=max(max(x.r,x.g),x.b);
  if(lo<0)x=lx+(x-lx)*lx/max(lx-lo,1e-5);
  if(hi>1)x=lx+(x-lx)*(1-lx)/max(hi-lx,1e-5);
  return x;
}
float3 tone(float3 c){
  float3 x=min(c+tone_a.x,1);x=lerp(x,set_lum(x,tone_a.y),tone_a.z);x=lerp(x,1,tone_a.w);
  return lerp(x,min(x,tone_b.x),tone_b.y);
}
float3 enc(float3 c){return pow(max(c,0),1/2.2);} float3 dec(float3 c){return pow(max(c,0),2.2);}
float3 oklab(float3 c){
  float3 m=pow(max(float3(dot(c,float3(.4122214708,.5363325363,.0514459929)),dot(c,float3(.2119034982,.6806995451,.1073969566)),dot(c,float3(.0883024619,.2817188376,.6299787005))),0),1/3.);
  return float3(dot(m,float3(.2104542553,.7936177850,-.0040720468)),dot(m,float3(1.9779984951,-2.4285922050,.4505937099)),dot(m,float3(.0259040371,.7827717662,-.8086757660)));
}
float3 unlab(float3 v){
  float3 m=float3(v.x+.3963377774*v.y+.2158037573*v.z,v.x-.1055613458*v.y-.0638541728*v.z,v.x-.0894841775*v.y-1.2914855480*v.z);m=m*m*m;
  return float3(dot(m,float3(4.0767416621,-3.3077115913,.2309699292)),dot(m,float3(-1.2684380046,2.6097574011,-.3413193965)),dot(m,float3(-.0041960863,-.7034186147,1.7076147010)));
}
float3 spline(float2 uv,float mip){
  uint w,h,n;pyr.GetDimensions((uint)mip,w,h,n);float2 sz=float2(w,h),t=uv*sz-.5,i=floor(t),f=t-i,f2=f*f,f3=f2*f;
  float2 w0=(1-f)*(1-f)*(1-f)/6,w1=(3*f3-6*f2+4)/6,w2=(-3*f3+3*f2+3*f+1)/6,w3=f3/6,g0=w0+w1,g1=w2+w3,h0=(i-.5+w1/g0)/sz,h1=(i+1.5+w3/g1)/sz;
  return g0.y*(g0.x*pyr.SampleLevel(samp,h0,mip).rgb+g1.x*pyr.SampleLevel(samp,float2(h1.x,h0.y),mip).rgb)
        +g1.y*(g0.x*pyr.SampleLevel(samp,float2(h0.x,h1.y),mip).rgb+g1.x*pyr.SampleLevel(samp,h1,mip).rgb);
}
float3 frost(float2 q,float s){
  float2 uv=(box.xy+q)/screen;float l=log2(max(s,1e-4)/1.9)+1;
  if(l<=0)return src.SampleLevel(samp,uv,0).rgb;
  if(l<1)return lerp(src.SampleLevel(samp,uv,0).rgb,spline(uv,0),l);
  l=min(l,levels);float lo=min(floor(l),levels-1);
  return lerp(spline(uv,lo-1),spline(uv,lo),saturate(l-lo));
}
float slope(float t){float u=1-t,u3=u*u*u;return u3*pow(max(1-u3*u,1e-5),-.75);}
float bend(float s,float eta){float a=atan(s);return tan(a-asin(clamp(sin(a)/eta,-1,1)));}
float inner(float2 p,float2 o,float grow,float s){return phi(field(p-o).x-grow,s);}

// Blur that grows from nothing, so nobody can tell where it starts.
float4 mist(float2 p){
  float2 q=p-centre[0].xy,h=centre[0].zw,at=(box.xy+p)/screen;
  float4 e=smoothstep(0,1,float4(q+h,h-q)/max(veil,1));float a=e.x*e.y*e.z*e.w;
  if(a<=0||any(at<0)||any(at>1))return 0;
  float o=smoothstep(0,.06,a);return float4(frost(p,optics.z*a*a)*(1-edge.z*a)*o,o);
}

float4 main(float4 pos:SV_Position,float2 uv:TEXCOORD0):SV_Target{
  float2 p=pos.xy;if(veil.x>0)return mist(p);
  float3 dg=field(p);float gl=max(length(dg.yz),1e-3),d=dg.x/gl;float2 n=dg.yz/gl;
  float cov=cover(d),dark=0;
  if(cov<1){
    if(shade.z>0)dark=shade.z*(1-phi(field(p-float2(0,shade.x)).x,shade.y));
    if(edge.y>0&&d<2.5*pt){
      float ring=saturate(cover(d-max(.5*pt,1))-cov);
      dark=1-(1-dark)*(1-min(edge.y*ring,.45)*smoothstep(.12,.45,edge.w));
    }
    dark*=1-cov;
  }
  if(cov<=0)return float4(0,0,0,saturate(dark));
  float t=saturate(-d/max(optics.w,1));float3 c;
  if(t<1&&optics.x>0){
    float s=slope(t),r=optics.x*optics.w,ds=optics.y*.25;
    c=float3(frost(p-n*r*bend(s,ETA-ds),optics.z).r,frost(p-n*r*bend(s,ETA),optics.z).g,frost(p-n*r*bend(s,ETA+ds),optics.z).b);
  }else c=frost(p,optics.z);
  float3 g=tone(c*(1-edge.z));
  if(tint.w>0){float3 lab=oklab(dec(g));g=lerp(g,enc(unlab(float3(clamp(tint.x+(lab.x-.5)*.3,.05,.98),tint.yz))),tint.w);}
  // A line of light just inside the edge, in the colour of what is behind.
  float fa=dot(n,LIGHT),sp=lighting.x;
  float dir=fa>0?sp+(1-sp)*fa*fa:sp+(.4-sp)*fa*fa;
  float li=exp(d/(.25*pt*(1+sp)));
  float3 hi=(lum(g)+(g-lum(g))*2.2)*1.45+.05;
  g=lerp(g,hi,saturate(li*dir*lighting.y*2.5));
  if(-d<45*pt){
    float2 o=-LIGHT*40*pt;
    if(lighting.z>0)g+=lighting.z*(inner(p,o,40*pt,5*pt)+inner(p,-o,40*pt,5*pt));
    if(lighting.w>0)g-=lighting.w*inner(p,o,40*pt,15*pt);
    if(edge.x>0){float2 h=-LIGHT*1.25*pt;g+=edge.x*(inner(p,h,0,.125*pt)+inner(p,-h,0,.125*pt));}
  }
  g+=tone_b.w*(1-saturate(g));
  return float4(saturate(g)*cov,saturate(cov+dark));
}
