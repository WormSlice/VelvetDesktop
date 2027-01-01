// A sheet of velvet over raised letters, seen by a camera, that somebody pulls away from above. Premultiplied: where
// the sheet is gone there is only its shadow. Lengths are in heights of the window, y down, z towards the viewer.
cbuffer C:register(b0){float2 R;float T;float asp;float2 at;float zoom;float roll;float tilt;float relief;float tense;float pull;float light;float from;float high;float glint;float2 box;float2 dots;float3 area;};
Texture2D<float2> tex:register(t0);Texture2D<float2> map:register(t1);SamplerState S:register(s0);
float h2(float2 p){p=frac(p*float2(123.34,456.21));p+=dot(p,p+45.32);return frac(p.x*p.y);}
float ns(float2 p){float2 i=floor(p),f=frac(p);f=f*f*f*(f*(f*6-15)+10);return lerp(lerp(h2(i),h2(i+float2(1,0)),f.x),lerp(h2(i+float2(0,1)),h2(i+1),f.x),f.y);}
static const float2x2 rot=float2x2(.8,.6,-.6,.8);

// The hand: above the window, a little to the right.
static const float2 hand=float2(.16,-.95);
// How far along its way a point at this distance from the hand is: the near ones leave first.
float gone(float r){float k=saturate((pull*1.75-r*.52)/.72);return k*k*(1.35-.35*k);}
// The point of the sheet that is now at p. z = how gathered it is there.
float3 sheet(float2 p){
  if(pull<=0)return float3(p,0);
  float2 d=p-hand;float r=length(d),a=atan2(d.x,d.y),lo=r,hi=3.4;
  [unroll]for(int i=0;i<11;i++){float m=.5*(lo+hi);if(m*(1-gone(m))<r)lo=m;else hi=m;}
  float s=gone(lo);a/=1-.72*s;
  return float3(hand+lo*float2(sin(a),cos(a)),s);
}
// Inside the sheet: over 0, in heights.
float inside(float2 q){
  float2 e=float2(asp*.5+.10,.60)-abs(q);
  e+=.018*float2(sin(q.y*9+1),sin(q.x*7+2));
  return min(e.x,e.y);
}
// Soft folds with a crest, like cloth that somebody dropped.
float crest(float n){n=n*2-1;return 1-sqrt(n*n+.012);}
float folds(float2 q){
  q+=float2(6.3,2.35);
  float2 w=float2(ns(q*1.5+float2(3.1,T*.06)),ns(q*1.5+float2(9.7,-T*.05)))-.5;
  float2 u=mul(rot,q)*float2(1.5,4.2)+w*2.3;
  float a=crest(ns(u+float2(0,T*.05)));
  float b=crest(ns(mul(rot,u)*1.9+w*2+7.7));
  float c=crest(ns(u*3.7+w*3+21));
  return a*.070+b*.032*(.35+a)+c*.008;
}
// Height of the sheet at a place of the window.
float height(float2 p){
  float3 q=sheet(p);
  float2 uv=p/box+.5;
  float2 up=(any(uv<0)||any(uv>1))?0:tex.SampleLevel(S,uv,0);
  float flat=saturate(up.y*1.9)*relief;
  float h=folds(q.xy)*(1-.80*flat);
  // The letters hold it until it leaves.
  h+=up.x*.064*relief;
  float2 d=p-hand;float a=atan2(d.x,d.y),r=length(d);
  if(tense>0||q.z>0){
    float2 o=q.xy-hand;float b=atan2(o.x,o.y);
    float g=crest(ns(float2(b*15+.6*ns(q.xy*3),length(o)*.55+2)))*.9+crest(ns(float2(b*34,length(o)*.8)))*.35;
    h+=g*(.035*tense*smoothstep(1.55,.55,r)+.10*q.z);
  }
  return h;
}
