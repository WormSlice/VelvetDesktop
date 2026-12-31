float4 jelly(float2 p,float2 c,float s,float seed){
  float ph=T*(.9+.2*h1(seed))+seed*3,pulse=.5+.5*sin(ph);
  float2 q=(p-c)/s;q=turn(q,.16*sin(T*.13+seed*5));
  float w=1+.13*pulse,ht=.82-.14*pulse;
  float2 b=float2(q.x/w,q.y/ht);
  float d=length(b)-1;
  float rim=sin(atan2(b.y,b.x)*9)*.035;
  float bell=ss(.02,-.02,d)*ss(-.16+rim,-.1+rim,q.y);
  float3 tint=lerp(float3(.35,.72,1.),float3(.86,.45,1.),h1(seed+2));
  float a=0;float3 col=0;
  // Tentacles and the frilly arms, brighter near the bell.
  float dn=-q.y;
  if(dn>-.15&&dn<4.2){
    float sway=.12*dn;
    for(int i=0;i<9;i++){
      float f=(i/8.-.5)*1.7,l=2.1+1.8*h1(seed+i);
      float x=f*(1-.1*dn*.5)+sway*sin(dn*1.9-ph*.9+i*.9+seed)*.9;
      float e=abs(q.x-x);
      a+=(exp(-e*52)*.55+exp(-e*13)*.07)*ss(l,l*.3,dn)*ss(-.16,.02,dn);
    }
    for(int j=0;j<4;j++){
      float x=(j/3.-.5)*.62+.16*sin(dn*2.6-ph+j*1.7)*(.3+dn*.5);
      float wd=.1*(1+.5*sin(dn*17+j*2-ph*2))*ss(1.9,.2,dn);
      a+=ss(wd,wd*.3,abs(q.x-x))*.2*ss(1.9,.3,dn)*ss(-.16,.05,dn);
    }
  }
  col+=tint*a;
  float th=saturate(1-length(b));
  float ribs=pow(.5+.5*cos(atan2(q.x,q.y+.15)*22),4);
  float3 bl=tint*(.22+.8*pow(saturate(1+d),6))+tint*ribs*.16*saturate(length(b)*1.3);
  bl+=float3(1,.85,.95)*exp(-dot((q-float2(0,.18))*float2(1.5,2.6),(q-float2(0,.18))*float2(1.5,2.6))*4)*.5;
  bl+=exp(-dot((b-float2(-.42,.62))*float2(3,6),(b-float2(-.42,.62))*float2(3,6)))*.35;
  col+=bl*bell;
  float gl=exp(-length(q-float2(0,.2))*1.15)*.2;
  return float4(col+tint*gl*(.6+.6*pulse),saturate(bell*.5+a*.4));
}
float4 main(float4 pos:SV_Position,float2 uv:TEXCOORD0):SV_Target{
  float2 p=float2(uv.x*asp,1-uv.y);
  float3 c=lerp(float3(.004,.016,.045),float3(.02,.16,.27),pow(p.y,1.6));
  float a=(p.x-asp*.45)/(1.9-p.y);
  float ray=ns1(a*9+T*.05)*ns1(a*23-T*.07);
  c+=float3(.12,.42,.52)*pow(ray,1.7)*ss(.05,1.1,p.y)*1.1;
  // Dust drifting in three depths.
  for(int l=0;l<3;l++){
    float s=14+9*l;float2 g=(p+float2(T*.006*(l+1),-T*.011*(l+1)))*s,i=floor(g);float2 o=h22(i+l*31);
    float e=length(frac(g)-.2-.6*o);
    c+=float3(.45,.75,.85)*ss(.055,.0,e)*step(.6,h2(i+l*7))*.32;
  }
  float3 far=float3(.02,.09,.15);
  for(int k=0;k<7;k++){
    float s=k+1,z=k/6.;
    float sz=lerp(.036,.12,z*z);
    float sp=.006+.006*h1(s+9);
    float y=frac(h1(s*3.3)+T*sp)*1.9-.35;
    float x=(.08+.84*frac(h1(s*5.7+1)+k*.27))*asp+.05*sin(T*.11+s*2.4);
    float4 j=jelly(p,float2(x,y),sz,s*2.3);
    float3 jc=lerp(far*.4+j.rgb*.32,j.rgb,.25+.75*z);
    c=c*(1-j.a*.45*z)+jc*lerp(.55,1,z);
  }
  c=1-exp(-c*1.35);
  c+=(h2(pos.xy)-.5)/180;
  return float4(c,1);
}
