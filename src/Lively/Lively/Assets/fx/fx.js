'use strict';
// Screen animations. The host shows this page over a capture of the whole screen (taskbar included), so the first
// frame is the screen itself; the capture is cut into pieces moved on the GPU, and the last frame is the screen
// again before the window goes away.
//   sword: four blade strokes from behind the glass; light leaks through the cracks, the screen explodes toward you
//          in shards and sparks, hangs in the air and builds itself back.
//   hole:  a black hole is born in the middle and eats the desktop in order: the icons, the widgets, every window,
//          the taskbar, then the wallpaper itself, bending the light around it, until all is black; then it
//          vanishes in a flash and the screen comes back on a shock wave.
//   dust:  the screen burns into embers and ash from left to right, then comes back.

const post = m => window.chrome?.webview?.postMessage(JSON.stringify(m));
const query = new URLSearchParams(location.search);
const effect = query.get('effect') || 'sword';
const MODE = { sword: 0, hole: 1, dust: 2 }[effect] ?? 0;

const cv = document.getElementById('c');
const dpr = window.devicePixelRatio || 1;
const W = Math.round(innerWidth * dpr), H = Math.round(innerHeight * dpr);
cv.width = W;
cv.height = H;
const gl = cv.getContext('webgl2', { antialias: true, alpha: false, premultipliedAlpha: true, preserveDrawingBuffer: false });
gl?.pixelStorei(gl.UNPACK_COLORSPACE_CONVERSION_WEBGL, gl.NONE);
const CX = W / 2, CY = H / 2, MAXR = Math.hypot(W, H) / 2 * 1.04;
const S = H / 1080; // speeds and sizes are tuned on a 1080-pixel-high screen

// ---------- Sword timeline ----------
const SW = { S: [0.40, 0.78, 1.16, 1.55], SD: 0.13, T0: 2.05, T1: 3.25, T2: 4.45, END: 5.0 };
const LINES = [[0, 0, W, H], [W, 0, 0, H], [0, CY, W, CY], [CX, 0, CX, H]];
const glsl = n => n.toFixed(4);

// ---------- Shaders: shards / ash (sword, dust) ----------
const PIECE_VS = `#version 300 es
precision highp float;
layout(location=0) in vec4 iAB;
layout(location=1) in vec4 iCD;
layout(location=2) in vec4 iSeed;
layout(location=3) in vec4 iInfo; // centre x, y, normalised distance, start time
uniform vec2 uRes; uniform vec2 uC; uniform float uT; uniform int uMode; uniform float uS;
out vec2 vUv; out vec2 vQ; out vec4 vTint; out float vCrack; out float vAlpha;
const float S1 = ${glsl(SW.S[0])}, S2 = ${glsl(SW.S[1])}, S3 = ${glsl(SW.S[2])}, S4 = ${glsl(SW.S[3])}, SD = ${glsl(SW.SD)};
const float T0 = ${glsl(SW.T0)}, T1 = ${glsl(SW.T1)}, T2 = ${glsl(SW.T2)};

vec2 rot(vec2 v, float a) { float c = cos(a), s = sin(a); return vec2(c * v.x - s * v.y, s * v.x + c * v.y); }
float side(vec2 a, vec2 b, vec2 p) { return sign((b.x - a.x) * (p.y - a.y) - (b.y - a.y) * (p.x - a.x)); }
vec2 nrm(vec2 a, vec2 b) { vec2 d = normalize(b - a); return vec2(-d.y, d.x); }
float hit(float s, float k) { return exp(-max(uT - s, 0.0) * k) * step(s, uT); }

void main() {
    int k = gl_VertexID % 6;
    int idx = k == 0 ? 0 : k == 1 ? 1 : k == 2 ? 2 : k == 3 ? 0 : k == 4 ? 2 : 3;
    vec2 p = idx == 0 ? iAB.xy : idx == 1 ? iAB.zw : idx == 2 ? iCD.xy : iCD.zw;
    vQ = idx == 0 ? vec2(0, 0) : idx == 1 ? vec2(1, 0) : idx == 2 ? vec2(1, 1) : vec2(0, 1);
    vUv = p / uRes;
    vec2 c = iInfo.xy;
    vTint = vec4(1.0); vCrack = 0.0; vAlpha = 1.0;
    vec2 pos = p;

    if (uMode == 0) {
        float sh = 10.0 * hit(S1, 13.0) + 11.0 * hit(S2, 13.0) + 12.0 * hit(S3, 13.0) + 20.0 * hit(S4, 10.0)
                 + 26.0 * hit(T0, 7.0) * step(uT, T1);
        vec2 shake = vec2(sin(uT * 97.0), cos(uT * 83.0)) * sh * uS;
        // Every stroke splits the glass along its line; the gaps widen while the light pushes through.
        vec2 tl = vec2(0), br = uRes, tr = vec2(uRes.x, 0), bl = vec2(0, uRes.y);
        vec2 ml = vec2(0, uC.y), mr = vec2(uRes.x, uC.y), mt = vec2(uC.x, 0), mb = vec2(uC.x, uRes.y);
        float g = 2.4 * uS * (1.0 + 1.8 * smoothstep(S4, T0, uT)) * (1.0 - smoothstep(T1, T2, uT)) * step(uT, T2 + 0.05);
        vec2 split = nrm(tl, br) * side(tl, br, c) * g * smoothstep(S1 + 0.04, S1 + SD, uT)
                   + nrm(tr, bl) * side(tr, bl, c) * g * smoothstep(S2 + 0.04, S2 + SD, uT)
                   + nrm(ml, mr) * side(ml, mr, c) * g * smoothstep(S3 + 0.04, S3 + SD, uT)
                   + nrm(mt, mb) * side(mt, mb, c) * g * 1.4 * smoothstep(S4 + 0.04, S4 + SD, uT);
        // Before it gives way every shard trembles.
        float pre = smoothstep(S4 + 0.1, T0, uT) * step(uT, T0);
        vec2 trem = vec2(sin(uT * 61.0 + iSeed.x * 40.0), cos(uT * 53.0 + iSeed.y * 40.0)) * pre * 2.2 * uS;
        vCrack = smoothstep(iInfo.z * 1.1 - 0.05, iInfo.z * 1.1 + 0.05, (uT - S1) * 1.5) * (1.0 - smoothstep(T2 - 0.2, T2 + 0.2, uT));
        // Thrown out toward you, slowing to a float, then the film runs back.
        float f = 0.0, f1 = 1.1 * (1.0 - exp(-(T1 - T0) * 2.4));
        if (uT > T0 && uT < T1) f = 1.1 * (1.0 - exp(-(uT - T0) * 2.4));
        else if (uT >= T1 && uT < T2) { float r = (T2 - uT) / (T2 - T1); f = f1 * r * r * (3.0 - 2.0 * r); }
        vec2 dir = length(c - uC) > 1.0 ? normalize(c - uC) : vec2(0, -1);
        dir = rot(dir, (iSeed.w - 0.5) * 0.7);
        float speed = (420.0 + 1100.0 * iSeed.x) * uS;
        float scale = 1.0 + (0.1 + 0.75 * iSeed.y * iSeed.y) * f;
        float ang = (iSeed.z - 0.5) * 5.5 * f;
        pos = c + rot(p - c, ang) * scale + dir * speed * f + vec2(0, 160.0 * uS) * f * f + split + shake + trem;
        // Light catching each shard as it turns.
        float spec = pow(max(0.0, sin(ang * 2.3 + iSeed.w * 6.283)), 8.0) * min(f * 4.0, 1.0);
        vTint = vec4(vec3(0.97, 1.0, 1.06) * (1.0 + 1.4 * spec) * (1.0 - 0.18 * min(f * 3.0, 1.0) * iSeed.y), 1.0);
        vCrack = max(vCrack, min(f * 5.0, 1.0));
    } else {
        // Burns from left to right: the edge glows, the piece rises as an ember and turns to ash.
        float e = uT - iInfo.w;
        if (e > 0.0) {
            vec2 drift = vec2((40.0 + 150.0 * iSeed.x) * e + 26.0 * sin(e * 3.1 + iSeed.y * 6.283),
                              -(70.0 + 160.0 * iSeed.z) * e - 40.0 * e * e) * uS;
            float ang = (iSeed.w - 0.5) * 5.0 * e;
            float scale = max(0.0, 1.0 - 0.55 * e);
            pos = c + rot(p - c, ang) * scale + drift;
            vec3 ember = vec3(1.9, 0.75, 0.22);
            vec3 ash = vec3(0.35, 0.33, 0.32);
            vTint = vec4(mix(mix(vec3(1.0), ember, smoothstep(0.0, 0.18, e)), ash, smoothstep(0.35, 0.9, e)), 1.0);
            vAlpha = 1.0 - smoothstep(0.45, 1.35, e);
        } else {
            float glow = exp(e * 9.0) * step(0.05, uT);
            vTint = vec4(mix(vec3(1.0), vec3(1.6, 0.85, 0.4), glow * 0.6), 1.0);
        }
    }
    gl_Position = vec4(pos.x / uRes.x * 2.0 - 1.0, 1.0 - pos.y / uRes.y * 2.0, 0.0, 1.0);
}`;

const PIECE_FS = `#version 300 es
precision highp float;
in vec2 vUv; in vec2 vQ; in vec4 vTint; in float vCrack; in float vAlpha;
uniform sampler2D uTex; uniform float uS; uniform float uAb; uniform float uDim; uniform float uGlow;
out vec4 o;
void main() {
    // Chromatic split on every hit.
    vec2 dir = (vUv - 0.5) * uAb;
    vec3 col = vec3(texture(uTex, vUv + dir).r, texture(uTex, vUv).g, texture(uTex, vUv - dir).b);
    float l = dot(col, vec3(0.299, 0.587, 0.114));
    col = mix(col, vec3(l), uDim * 0.6) * (1.0 - uDim * 0.35) * vTint.rgb;
    // Cracks: lines of light where the glass broke.
    vec2 fw = max(fwidth(vQ), vec2(1e-5));
    float ex = min(vQ.x, 1.0 - vQ.x) / fw.x, ey = min(vQ.y, 1.0 - vQ.y) / fw.y;
    float d = min(ex, ey);
    float edge = 1.0 - smoothstep(0.0, 1.4 * max(uS, 1.0), d);
    float halo = exp(-d / (3.0 * max(uS, 1.0)));
    vec3 light = vec3(0.85, 0.94, 1.0);
    col = mix(col, light, edge * vCrack * min(uGlow, 1.0) * 0.9) + light * halo * vCrack * max(uGlow - 1.0, 0.0) * 0.45;
    o = vec4(col * vAlpha, vAlpha);
}`;

const FULL_VS = `#version 300 es
void main() { vec2 p = vec2((gl_VertexID << 1) & 2, gl_VertexID & 2); gl_Position = vec4(p * 2.0 - 1.0, 0.0, 1.0); }`;

const NOISE = `
float hash(vec2 p) { return fract(sin(dot(p, vec2(127.1, 311.7))) * 43758.5453); }
float noise(vec2 p) { vec2 i = floor(p), f = fract(p); f = f * f * (3.0 - 2.0 * f);
    return mix(mix(hash(i), hash(i + vec2(1, 0)), f.x), mix(hash(i + vec2(0, 1)), hash(i + vec2(1, 1)), f.x), f.y); }
float fbm(vec2 p) { float v = 0.0, a = 0.5; for (int i = 0; i < 5; i++) { v += a * noise(p); p *= 2.03; a *= 0.5; } return v; }`;

// The light behind the glass: shows through the cracks and fills the screen when it explodes.
const LIGHT_FS = `#version 300 es
precision highp float;
uniform vec2 uRes; uniform vec2 uC; uniform float uT; uniform float uLight;
out vec4 o;
${NOISE}
void main() {
    vec2 p = vec2(gl_FragCoord.x, uRes.y - gl_FragCoord.y);
    vec2 d = p - uC; float r = length(d) / uRes.y; float a = atan(d.y, d.x);
    float rays = pow(0.5 + 0.5 * sin(a * 13.0 + sin(a * 5.0) * 2.0 + uT * 0.5), 6.0) * 0.6
               + pow(0.5 + 0.5 * sin(a * 31.0 - uT * 0.35), 14.0) * 0.5;
    float neb = fbm(vec2(a * 3.0, r * 4.0 - uT * 0.4));
    vec3 col = vec3(0.45, 0.68, 1.0) * (exp(-r * 2.4) * 1.4 + rays * exp(-r * 1.3) * 0.9) * (0.75 + 0.5 * neb)
             + vec3(1.0) * exp(-r * 8.0) * 1.6;
    o = vec4(col * uLight, 1.0);
}`;

const OVER_FS = `#version 300 es
precision highp float;
uniform vec2 uRes; uniform vec2 uC; uniform float uT; uniform float uS; uniform float uFlash; uniform float uGlint;
uniform vec4 uLines[4]; uniform float uStarts[4];
out vec4 o;
const float SD = ${glsl(SW.SD)}, T0 = ${glsl(SW.T0)};
float seg(vec2 p, vec2 a, vec2 b) { vec2 ab = b - a; float h = clamp(dot(p - a, ab) / dot(ab, ab), 0.0, 1.0); return length(p - a - ab * h); }
vec3 stroke(vec2 p, vec2 a, vec2 b, float s0, float w) {
    float s = (uT - s0) / SD;
    if (s < -0.4) return vec3(0);
    vec2 tip = mix(a, b, clamp(s, 0.0, 1.0));
    float d = seg(p, a, tip);
    float fade = 1.0 - smoothstep(0.9, 2.6, s);
    float core = exp(-d * d / (2.0 * pow(2.4 * w * uS, 2.0)));
    float glow = exp(-d / (26.0 * w * uS)) * 0.6;
    float flare = exp(-length(p - tip) / (70.0 * w * uS)) * (1.0 - smoothstep(0.9, 1.3, s));
    float pierce = exp(-length(p - a) / (90.0 * uS)) * exp(-max(uT - s0 + 0.08, 0.0) * 9.0) * step(s0 - 0.08, uT);
    // The cut keeps burning until the glass gives way.
    float scar = exp(-d / (5.0 * uS)) * step(1.0, s) * (0.22 + 0.9 * smoothstep(s0 + SD, T0, uT)) * (1.0 - smoothstep(T0, T0 + 0.15, uT));
    return vec3(0.7, 0.86, 1.0) * (core * 1.6 + glow) * fade * w + vec3(1.0) * (flare * 1.4 + pierce * 1.6) + vec3(0.75, 0.9, 1.0) * scar;
}
void main() {
    vec2 p = vec2(gl_FragCoord.x, uRes.y - gl_FragCoord.y);
    vec3 add = vec3(0);
    for (int k = 0; k < 4; k++) add += stroke(p, uLines[k].xy, uLines[k].zw, uStarts[k], k == 3 ? 1.6 : 1.0);
    // A glint where the first blade will come through.
    vec2 g = p - vec2(0.0);
    float gli = exp(-length(g) / (40.0 * uS)) + exp(-abs(g.x - g.y) / (2.0 * uS)) * exp(-length(g) / (160.0 * uS));
    add += vec3(0.85, 0.93, 1.0) * gli * uGlint;
    // Vignette while it builds up.
    vec2 q = p / uRes - 0.5;
    float vig = smoothstep(0.35, 0.8, length(q)) * 0.45 * uGlint;
    o = vec4(add + vec3(uFlash), vig);
}`;

// Sparks off the blades and glass dust from the explosion: no buffers, everything comes from the vertex id.
const SPARK_VS = `#version 300 es
precision highp float;
uniform vec2 uRes; uniform vec2 uC; uniform float uT; uniform float uS; uniform vec4 uLines[4]; uniform float uStarts[4];
out vec3 vCol;
const float SD = ${glsl(SW.SD)}, T0 = ${glsl(SW.T0)};
float h(float n) { return fract(sin(n * 127.1 + 311.7) * 43758.5453); }
void main() {
    int i = gl_VertexID;
    vec2 pos; float age, life, size; vec3 col;
    if (i < 2400) {
        int k = i / 600; float j = float(i % 600) + float(k) * 613.0;
        vec4 L = uLines[k];
        float u = h(j * 1.31);
        age = uT - (uStarts[k] + u * SD);
        life = 0.35 + 0.85 * h(j * 2.17);
        vec2 dir = normalize(L.zw - L.xy), n = vec2(-dir.y, dir.x);
        float sd = h(j * 3.71) < 0.5 ? -1.0 : 1.0;
        vec2 v = (n * sd * (150.0 + 950.0 * h(j * 4.33)) + dir * (250.0 + 900.0 * h(j * 5.97))) * uS * (k == 3 ? 1.4 : 1.0);
        pos = mix(L.xy, L.zw, u) + v * age + vec2(0.0, 1300.0 * uS) * age * age;
        col = mix(vec3(1.0), vec3(1.0, 0.55, 0.18), clamp(age / life * 1.4, 0.0, 1.0)) * 1.6;
        size = (1.5 + 3.0 * h(j * 6.13)) * uS;
    } else {
        float j = float(i - 2400);
        age = uT - T0 - h(j * 1.77) * 0.12;
        life = 0.9 + 1.0 * h(j * 2.93);
        vec2 o = uC + (vec2(h(j * 3.11), h(j * 4.79)) - 0.5) * uRes * 0.7;
        vec2 d = normalize(o - uC + 0.001);
        pos = o + d * (300.0 + 1700.0 * h(j * 5.37)) * uS * age * (1.0 - 0.3 * age) + vec2(0.0, 260.0 * uS) * age * age;
        col = vec3(0.75, 0.9, 1.0) * (1.0 + 1.5 * h(j * 7.1));
        size = (1.0 + 3.5 * h(j * 6.71)) * uS;
    }
    float alive = step(0.0, age) * step(age, life);
    float k = alive > 0.0 ? 1.0 - age / life : 0.0;
    gl_Position = alive > 0.0 ? vec4(pos.x / uRes.x * 2.0 - 1.0, 1.0 - pos.y / uRes.y * 2.0, 0.0, 1.0) : vec4(-9.0, -9.0, 0.0, 1.0);
    gl_PointSize = max(size * (0.4 + 0.6 * k), 1.0);
    vCol = col * k;
}`;
const SPARK_FS = `#version 300 es
precision highp float;
in vec3 vCol; out vec4 o;
void main() { float d = length(gl_PointCoord - 0.5); float a = smoothstep(0.5, 0.0, d); o = vec4(vCol * a, 0.0); }`;

// ---------- Shaders: black hole ----------
// Each layer (icon, widget, window, taskbar, wallpaper tile) is a grid of cells; every vertex falls in on its own
// clock (the side nearer the hole first), so things stretch and wind around it on the way in.
const HOLE_VS = `#version 300 es
precision highp float;
layout(location=0) in vec4 iRect;   // this cell
layout(location=1) in vec4 iParent; // the whole layer it belongs to
layout(location=2) in vec4 iSeed;
layout(location=3) in vec4 iInfo;   // start, duration, -, always drawn
uniform vec2 uRes; uniform vec2 uC; uniform float uT; uniform float uR; uniform float uS;
out vec2 vUv; out vec2 vQ; out vec2 vSize; out vec3 vTint; out float vAlpha;
void main() {
    int k = gl_VertexID % 6;
    int idx = k == 0 ? 0 : k == 1 ? 1 : k == 2 ? 2 : k == 3 ? 0 : k == 4 ? 2 : 3;
    vec2 q = idx == 0 ? vec2(0, 0) : idx == 1 ? vec2(1, 0) : idx == 2 ? vec2(1, 1) : vec2(0, 1);
    vec2 p = mix(iRect.xy, iRect.zw, q);
    vUv = p / uRes;
    vSize = iParent.zw - iParent.xy;
    vQ = (p - iParent.xy) / vSize;
    vTint = vec3(1.0); vAlpha = 1.0;
    float s = iInfo.x, D = iInfo.y;
    if (iInfo.w < 0.5 && uT < s - 0.4) { gl_Position = vec4(-9.0, -9.0, 0.0, 1.0); return; }
    vec2 c = (iParent.xy + iParent.zw) * 0.5;
    float dc = length(c - uC), dv = length(p - uC);
    float lag = 0.5 * D * clamp((dv - dc) / (dc + 60.0 * uS), -0.6, 0.6);
    float e = clamp((uT - s - lag) / D, 0.0, 1.0);
    vec2 pos = p;
    // It holds on, shaking, while the pull grows.
    float ant = smoothstep(s - 0.4, s, uT) * (1.0 - smoothstep(0.0, 0.2, e));
    vec2 toC = normalize(uC - p + 0.001);
    pos += (vec2(sin(uT * 83.0 + iSeed.x * 50.0), cos(uT * 71.0 + iSeed.y * 50.0)) * 3.0 + toC * 10.0) * uS * ant;
    if (e > 0.0) {
        float ee = e * e * (0.55 + 0.45 * e);
        vec2 d = p - uC;
        float rho = mix(length(d), uR * 1.3, ee);
        float th = atan(d.y, d.x) + (1.0 + 2.4 * iSeed.x) * ee * ee + 0.8 * ee;
        float fy = mix(1.0, 0.22, smoothstep(0.35, 1.0, e)); // falls into the plane of the disc
        pos = mix(pos, uC + vec2(cos(th), sin(th) * fy) * rho, smoothstep(0.0, 0.15, e));
        vTint = mix(vec3(1.0), vec3(2.2, 0.95, 0.45), smoothstep(0.5, 0.97, e));
        vAlpha = 1.0 - smoothstep(0.86, 1.0, e);
    }
    gl_Position = vec4(pos.x / uRes.x * 2.0 - 1.0, 1.0 - pos.y / uRes.y * 2.0, 0.0, 1.0);
}`;

const HOLE_FS = `#version 300 es
precision highp float;
in vec2 vUv; in vec2 vQ; in vec2 vSize; in vec3 vTint; in float vAlpha;
uniform sampler2D uCap; uniform sampler2D uWall; uniform sampler2D uTex; uniform sampler2D uGone;
uniform int uKind; uniform bool uMask; uniform bool uHasWall; uniform vec4 uWallX; uniform vec2 uRes; uniform float uT; uniform float uS;
out vec4 o;
// Without a wallpaper picture: the desktop itself, heavily blurred.
vec3 wall(vec2 p) { return uHasWall ? texture(uWall, p * uWallX.xy + uWallX.zw).rgb : textureLod(uCap, p / uRes, 6.0).rgb * 0.7; }
void main() {
    vec2 p = vUv * uRes;
    vec3 col; float a = 1.0;
    if (uKind == 1) {
        // The desktop: the screen as it was, and the wallpaper where something has already been pulled away.
        vec4 g = texture(uGone, vUv);
        float gone = (g.r * 256.0 + g.g) / 257.0 * 20.0;
        col = mix(texture(uCap, vUv).rgb, wall(p), smoothstep(gone, gone + 0.12, uT));
    } else if (uKind == 0) {
        col = texture(uCap, vUv).rgb;
        // Icons and widgets: only what differs from the wallpaper (the icon, not the square around it).
        if (uMask && uHasWall) a = smoothstep(0.06, 0.2, length(col - wall(p)));
    } else {
        col = texture(uTex, vQ).rgb;
        vec2 px = vQ * vSize, m = min(px, vSize - px); float rr = 8.0 * uS;
        if (m.x < rr && m.y < rr) a *= 1.0 - smoothstep(rr - 1.0, rr + 0.5, length(vec2(rr) - m));
    }
    a *= vAlpha;
    o = vec4(col * vTint * a, a);
}`;

// The hole itself: bends the light of everything behind it (a point lens: two images and an Einstein ring),
// its shadow, the accretion disc seen almost edge-on with its far side lensed over the top, Doppler-bright on the
// side that comes toward you; and at the end the flash and the shock wave that bring the screen back.
const LENS_FS = `#version 300 es
precision highp float;
uniform sampler2D uScene; uniform sampler2D uCap;
uniform vec2 uRes; uniform vec2 uC; uniform float uT; uniform float uR; uniform float uS; uniform float uDisk;
uniform float uStars; uniform float uFlash; uniform float uRet; uniform float uMax; uniform float uSpark;
out vec4 o;
${NOISE}
vec3 stars(vec2 p) {
    vec2 g = floor(p / (3.0 * uS));
    float h = hash(g);
    return vec3(0.75, 0.85, 1.0) * step(0.9975, h) * (0.4 + 0.6 * hash(g + 7.0));
}
vec3 disk(vec2 d, float R) {
    vec3 hot;
    vec3 acc = vec3(0.0);
    float dop = 1.0 + 0.8 * clamp(-d.x / (R * 3.0), -1.0, 1.0);
    // The flat disc, nearly edge-on: its near half crosses in front of the shadow.
    vec2 q = vec2(d.x, d.y / 0.2); float qr = length(q) / R; float qa = atan(q.y, q.x);
    float band = smoothstep(1.3, 1.6, qr) * (1.0 - smoothstep(2.4, 4.8, qr));
    float sp = uT * 2.6 / pow(max(qr, 1.0), 1.5);
    float turb = fbm(vec2(qa * 3.0 - sp * 2.0, qr * 2.6));
    hot = mix(vec3(1.0, 0.38, 0.08), vec3(1.0, 0.96, 0.88), smoothstep(3.6, 1.4, qr));
    float front = d.y > 0.0 ? 1.0 : smoothstep(R * 1.0, R * 1.05, length(d));
    acc += hot * band * (0.45 + 1.0 * turb) * dop * front * 1.35;
    // Its far side, bent over and under the shadow.
    float r = length(d) / R, a = atan(d.y, d.x);
    float ring = exp(-pow((r - 1.3) / 0.17, 2.0));
    float arc = smoothstep(0.2, -0.9, sin(a)) + 0.4 * smoothstep(-0.2, 0.9, sin(a));
    float rt = fbm(vec2(a * 5.0 + uT * 2.0, r * 3.0));
    acc += mix(vec3(1.0, 0.45, 0.12), vec3(1.0, 0.92, 0.8), rt) * ring * arc * (0.45 + 0.9 * rt) * dop * 1.15;
    // Photon ring and a warm haze.
    acc += vec3(1.0, 0.86, 0.66) * exp(-pow((r - 1.035) / 0.022, 2.0)) * 1.3;
    acc += vec3(1.0, 0.45, 0.18) * exp(-(r - 1.0) * 1.5) * 0.2 * step(1.0, r);
    return acc * uDisk;
}
void main() {
    vec2 p = vec2(gl_FragCoord.x, uRes.y - gl_FragCoord.y);
    vec2 d = p - uC; float r = length(d);
    if (uRet >= 0.0) {
        // Back: a shock wave runs out from the middle and the screen returns behind it.
        float rr = uRet * uMax * 1.15, w = 70.0 * uS;
        float wave = exp(-pow((r - rr) / w, 2.0));
        vec2 off = normalize(d + 0.001) * wave * 36.0 * uS * (1.0 - uRet * 0.5);
        vec2 uv = (p - off) / uRes, ab = off / uRes * 0.35;
        vec3 c = vec3(texture(uCap, uv + ab).r, texture(uCap, uv).g, texture(uCap, uv - ab).b);
        float shown = 1.0 - smoothstep(rr - w * 0.6, rr + w * 1.4, r);
        c = c * shown + vec3(0.75, 0.88, 1.0) * wave * 0.7 * (1.0 - uRet) + vec3(1.0, 0.95, 0.9) * uFlash * exp(-r / (uMax * 0.35));
        o = vec4(c, 1.0);
        return;
    }
    float R = max(uR, 0.5), Re = R * 1.55;
    vec3 col = vec3(0.0);
    if (r > R) {
        float rs = r - Re * Re / r;
        vec2 src = uC + d / r * rs;
        vec3 st = stars(src) * uStars;
        if (src.x >= 0.0 && src.y >= 0.0 && src.x < uRes.x && src.y < uRes.y) {
            vec4 sc = texture(uScene, vec2(src.x / uRes.x, 1.0 - src.y / uRes.y)); // the scene texture is stored bottom-up
            col = sc.rgb + st * (1.0 - sc.a);
        } else col = st;
        col *= 1.0 + 0.35 * exp(-pow((r - Re) / (0.3 * R), 2.0));
        col *= smoothstep(R, R * 1.1, r);
    }
    col += disk(d, R);
    // The spark it is born from.
    col += vec3(1.0, 0.9, 0.75) * exp(-r / (22.0 * uS)) * uSpark + vec3(0.8, 0.9, 1.0) * exp(-abs(d.y) / (2.0 * uS)) * exp(-abs(d.x) / (260.0 * uS)) * uSpark * 0.7;
    o = vec4(col + vec3(1.0, 0.95, 0.9) * uFlash * exp(-r / (uMax * 0.45)), 1.0);
}`;

function compile(vs, fs) {
    const prog = gl.createProgram();
    for (const [type, src] of [[gl.VERTEX_SHADER, vs], [gl.FRAGMENT_SHADER, fs]]) {
        const sh = gl.createShader(type);
        gl.shaderSource(sh, src);
        gl.compileShader(sh);
        if (!gl.getShaderParameter(sh, gl.COMPILE_STATUS)) throw new Error(gl.getShaderInfoLog(sh));
        gl.attachShader(prog, sh);
    }
    gl.linkProgram(prog);
    if (!gl.getProgramParameter(prog, gl.LINK_STATUS)) throw new Error(gl.getProgramInfoLog(prog));
    const u = {};
    const n = gl.getProgramParameter(prog, gl.ACTIVE_UNIFORMS);
    for (let i = 0; i < n; i++) {
        const name = gl.getActiveUniform(prog, i).name.replace('[0]', '');
        u[name] = gl.getUniformLocation(prog, name);
    }
    return { prog, u };
}

const rnd = (() => { let s = 0x9e3779b9; return () => ((s = Math.imul(s ^ (s >>> 15), 0x2c1b3c6d) ^ Math.imul(s ^ (s >>> 12), 0x297a2d39)) >>> 0) / 4294967296; })();

function texture(img, filter = gl.LINEAR) {
    const t = gl.createTexture();
    gl.bindTexture(gl.TEXTURE_2D, t);
    gl.texImage2D(gl.TEXTURE_2D, 0, gl.RGBA, gl.RGBA, gl.UNSIGNED_BYTE, img);
    gl.texParameteri(gl.TEXTURE_2D, gl.TEXTURE_MIN_FILTER, filter);
    gl.texParameteri(gl.TEXTURE_2D, gl.TEXTURE_MAG_FILTER, filter);
    gl.texParameteri(gl.TEXTURE_2D, gl.TEXTURE_WRAP_S, gl.CLAMP_TO_EDGE);
    gl.texParameteri(gl.TEXTURE_2D, gl.TEXTURE_WRAP_T, gl.CLAMP_TO_EDGE);
    return t;
}
async function loadImage(src) {
    const img = new Image();
    img.src = src;
    await img.decode();
    return img;
}

// ---------- Shards and ash ----------
// Shattered glass: rays out of the middle (along the four strokes too) crossed by uneven rings; each cell breaks in two.
function shards() {
    const strokes = [Math.atan2(H, W), Math.atan2(-H, -W), Math.atan2(H, -W), Math.atan2(-H, W), 0, Math.PI, Math.PI / 2, -Math.PI / 2];
    const angles = strokes.slice();
    for (let i = 0; i < 40; i++) angles.push(rnd() * Math.PI * 2 - Math.PI);
    angles.sort((a, b) => a - b);
    const rings = [0];
    const N = 12;
    for (let j = 1; j <= N; j++) rings.push(MAXR * Math.pow(j / N, 1.3) * (j === N ? 1.15 : 0.93 + rnd() * 0.12));
    const V = angles.map(a => rings.map((r, j) => {
        const aj = a + (j && !strokes.includes(a) ? (rnd() - 0.5) * 0.05 : 0);
        return [CX + Math.cos(aj) * r, CY + Math.sin(aj) * r];
    }));
    const out = [];
    for (let i = 0; i < angles.length; i++) {
        const i2 = (i + 1) % angles.length;
        for (let j = 0; j < N; j++) {
            const a = V[i][j], b = V[i2][j], c = V[i2][j + 1], d = V[i][j + 1];
            if (rnd() < 0.5) { out.push([a, b, c, c]); out.push([a, c, d, d]); }
            else { out.push([a, b, d, d]); out.push([b, c, d, d]); }
        }
    }
    return out.map(q => {
        const n = q[3] !== q[2] ? 4 : 3;
        const cx = (q[0][0] + q[1][0] + q[2][0] + (n === 4 ? q[3][0] : 0)) / n;
        const cy = (q[0][1] + q[1][1] + q[2][1] + (n === 4 ? q[3][1] : 0)) / n;
        return { q, cx, cy, d: Math.hypot(cx - CX, cy - CY) / MAXR, start: 0 };
    });
}
function vnoise(x, y) {
    const h = (a, b) => { const s = Math.sin(a * 127.1 + b * 311.7) * 43758.5453; return s - Math.floor(s); };
    const xi = Math.floor(x), yi = Math.floor(y), fx = x - xi, fy = y - yi;
    const u = fx * fx * (3 - 2 * fx), v = fy * fy * (3 - 2 * fy);
    return (h(xi, yi) * (1 - u) + h(xi + 1, yi) * u) * (1 - v) + (h(xi, yi + 1) * (1 - u) + h(xi + 1, yi + 1) * u) * v;
}
function ashTiles() {
    const size = Math.max(6, Math.round(8 * S)), out = [];
    for (let y = 0; y < H; y += size)
        for (let x = 0; x < W; x += size) {
            const x2 = Math.min(W, x + size), y2 = Math.min(H, y + size), cx = (x + x2) / 2, cy = (y + y2) / 2;
            const n = vnoise(cx / W * 5, cy / H * 4) * 0.7 + vnoise(cx / W * 17, cy / H * 13) * 0.3;
            out.push({ q: [[x, y], [x2, y], [x2, y2], [x, y2]], cx, cy, d: 0, start: 0.3 + (cx / W) * 1.55 + (n - 0.5) * 0.7 + rnd() * 0.05 });
        }
    return out;
}
// Dust timeline: burn (0-3.4), black (3.4-3.9), back from right to left (3.9-5.8).
function dustTime(t) {
    if (t < 3.4) return t;
    if (t < 3.9) return 3.4;
    if (t < 5.8) { const s = (t - 3.9) / 1.9; return 3.4 * (1 - s * s * (3 - 2 * s)); }
    return 0;
}

// ---------- Black hole layers ----------
const HOLE = { order: [], E: 0, bgStart: 0, END: 9 };
function holeSetup(layers, hasWall) {
    const items = (layers && layers.items) || [];
    const dist = r => Math.hypot(r.x + r.w / 2 - CX, r.y + r.h / 2 - CY);
    const of = k => items.filter(i => i.kind === k);
    const icons = of('icon').sort((a, b) => dist(a) - dist(b));
    const widgets = of('widget').concat(of('velvet')).sort((a, b) => dist(a) - dist(b));
    const wins = of('window'); // front to back
    const bars = of('taskbar');
    let t = 1.15;
    const schedule = (list, gap, dur) => {
        list.forEach((it, i) => { it.start = t + i * gap; it.dur = dur; });
        if (list.length) t = list[list.length - 1].start + Math.min(0.5, gap * 1.6);
    };
    schedule(icons, Math.min(0.085, 1.5 / Math.max(icons.length, 1)), 1.15);
    schedule(widgets, 0.2, 1.3);
    schedule(wins, 0.42, 1.75);
    schedule(bars, 0.25, 1.35);
    HOLE.bgStart = t + 0.25;
    HOLE.E = HOLE.bgStart + 1.9 + 1.0;
    HOLE.END = HOLE.E + 2.55;
    HOLE.objectsEnd = t;

    // When each part of the desktop loses what covered it: a picture of start times (16 bits in red and green).
    const gone = document.createElement('canvas');
    gone.width = W; gone.height = H;
    const g = gone.getContext('2d');
    g.fillStyle = 'rgb(255,255,0)';
    g.fillRect(0, 0, W, H);
    const pad = 18 * S;
    [...items].filter(i => i.start !== undefined).sort((a, b) => b.start - a.start).forEach(it => {
        const v = Math.round(Math.max(0, it.start - 0.4) / 20 * 65535);
        g.fillStyle = `rgb(${v >> 8},${v & 255},0)`;
        const p = it.kind === 'window' ? pad : 0;
        g.fillRect(it.x - p, it.y - p, it.w + p * 2, it.h + p * 2);
    });

    // Draw order, back to front: the desktop, icons, widgets, windows (back first), taskbar, our own bars.
    const cells = (it, cols, rows, always) => {
        const out = [], seed = [rnd(), rnd(), rnd(), rnd()];
        for (let j = 0; j < rows; j++)
            for (let i = 0; i < cols; i++) {
                const x0 = it.x + it.w * i / cols, x1 = it.x + it.w * (i + 1) / cols, y0 = it.y + it.h * j / rows, y1 = it.y + it.h * (j + 1) / rows;
                out.push([x0, y0, x1, y1, it.x, it.y, it.x + it.w, it.y + it.h, ...seed, it.start, it.dur, 0, always ? 1 : 0]);
            }
        return out;
    };
    const grid = it => [Math.max(2, Math.min(28, Math.round(it.w / (55 * S)))), Math.max(2, Math.min(20, Math.round(it.h / (55 * S))))];
    // The wallpaper goes last, nearest first.
    const tile = Math.round(26 * S), bg = [];
    for (let y = 0; y < H; y += tile)
        for (let x = 0; x < W; x += tile) {
            const x1 = Math.min(W, x + tile), y1 = Math.min(H, y + tile);
            const d = Math.hypot((x + x1) / 2 - CX, (y + y1) / 2 - CY) / MAXR;
            bg.push([x, y, x1, y1, x, y, x1, y1, rnd(), rnd(), rnd(), rnd(), HOLE.bgStart + d * 1.9 + rnd() * 0.15, 1.0, 0, 1]);
        }
    HOLE.order = [{ kind: 1, cells: bg }];
    for (const it of icons) HOLE.order.push({ kind: 0, mask: true, cells: cells(it, 2, 2, false) });
    for (const it of widgets) HOLE.order.push({ kind: 0, mask: true, cells: cells(it, ...grid(it), false) });
    for (const it of [...wins].reverse()) HOLE.order.push({ kind: it.tex ? 2 : 0, tex: it.tex, cells: cells(it, ...grid(it), true) });
    for (const it of bars) HOLE.order.push({ kind: 0, cells: cells(it, ...grid(it), false) });
    return gone;
}
function holeRadius(t) {
    const E = HOLE.E, b = HOLE.bgStart;
    if (t < 0.45) return 0;
    if (t < 1.15) { const s = (t - 0.45) / 0.7; return 18 * S * s * s * (3 - 2 * s); }
    if (t < b) return 18 * S + 34 * S * Math.min(1, (t - 1.15) / Math.max(0.5, b - 1.15));
    if (t < E - 0.3) return 52 * S + (MAXR * 1.08 - 52 * S) * Math.pow((t - b) / (E - 0.3 - b), 2.3);
    return MAXR * 1.08;
}

// ---------- Setup and frames ----------
let piece, light, over, spark, hole, lens;
let vao, count = 0, capTex, wallTex = null, goneTex, fbo, sceneTex, start = 0, running = false;
const winTex = {};
let holeBuf = null, wallX = [1, 1, 0, 0];

async function setup(img) {
    capTex = texture(img);
    if (MODE === 1) {
        gl.generateMipmap(gl.TEXTURE_2D);
        gl.texParameteri(gl.TEXTURE_2D, gl.TEXTURE_MIN_FILTER, gl.LINEAR_MIPMAP_LINEAR);
        hole = compile(HOLE_VS, HOLE_FS);
        lens = compile(FULL_VS, LENS_FS);
        let layers = null;
        const lsrc = query.get('layers');
        if (lsrc) try { layers = await (await fetch(lsrc)).json(); } catch (e) { post({ action: 'log', step: 'layers', error: String(e) }); }
        post({ action: 'log', step: 'layers', items: layers ? layers.items.length : 0, wall: !!(layers && layers.wall) });
        if (layers && layers.wall) try {
            const wi = await loadImage(layers.wall);
            wallTex = texture(wi);
            // "Fill": the picture covers the screen, centred.
            const sc = Math.max(W / wi.naturalWidth, H / wi.naturalHeight), dw = wi.naturalWidth * sc, dh = wi.naturalHeight * sc;
            wallX = [1 / dw, 1 / dh, -((W - dw) / 2) / dw, -((H - dh) / 2) / dh];
        } catch (e) { wallTex = null; post({ action: 'log', step: 'wall', error: String(e) }); }
        for (const it of (layers && layers.items) || [])
            if (it.tex && !winTex[it.tex])
                try { winTex[it.tex] = texture(await loadImage(new URL(it.tex, lsrc).href)); } catch { it.tex = null; }
        goneTex = texture(holeSetup(layers, !!wallTex), gl.NEAREST);
        post({ action: 'log', step: 'scene', windows: Object.keys(winTex).length, end: HOLE.END.toFixed(1) });
        // One buffer for every cell; each draw points the attributes at its own range.
        const all = HOLE.order.flatMap(o => o.cells);
        const data = new Float32Array(all.length * 16);
        all.forEach((c, i) => data.set(c, i * 16));
        let at = 0;
        for (const o of HOLE.order) { o.first = at; at += o.cells.length; }
        vao = gl.createVertexArray();
        gl.bindVertexArray(vao);
        holeBuf = gl.createBuffer();
        gl.bindBuffer(gl.ARRAY_BUFFER, holeBuf);
        gl.bufferData(gl.ARRAY_BUFFER, data, gl.STATIC_DRAW);
        for (let a = 0; a < 4; a++) { gl.enableVertexAttribArray(a); gl.vertexAttribDivisor(a, 1); }
        sceneTex = gl.createTexture();
        gl.bindTexture(gl.TEXTURE_2D, sceneTex);
        gl.texStorage2D(gl.TEXTURE_2D, 1, gl.RGBA8, W, H);
        gl.texParameteri(gl.TEXTURE_2D, gl.TEXTURE_MIN_FILTER, gl.LINEAR);
        gl.texParameteri(gl.TEXTURE_2D, gl.TEXTURE_MAG_FILTER, gl.LINEAR);
        gl.texParameteri(gl.TEXTURE_2D, gl.TEXTURE_WRAP_S, gl.CLAMP_TO_EDGE);
        gl.texParameteri(gl.TEXTURE_2D, gl.TEXTURE_WRAP_T, gl.CLAMP_TO_EDGE);
        fbo = gl.createFramebuffer();
        gl.bindFramebuffer(gl.FRAMEBUFFER, fbo);
        gl.framebufferTexture2D(gl.FRAMEBUFFER, gl.COLOR_ATTACHMENT0, gl.TEXTURE_2D, sceneTex, 0);
        gl.bindFramebuffer(gl.FRAMEBUFFER, null);
    } else {
        piece = compile(PIECE_VS, PIECE_FS);
        if (MODE === 0) {
            light = compile(FULL_VS, LIGHT_FS);
            over = compile(FULL_VS, OVER_FS);
            spark = compile(SPARK_VS, SPARK_FS);
        }
        const pieces = MODE === 0 ? shards() : ashTiles();
        count = pieces.length;
        const data = new Float32Array(count * 16);
        pieces.forEach((p, i) => {
            const q = p.q;
            data.set([q[0][0], q[0][1], q[1][0], q[1][1], q[2][0], q[2][1], q[3][0], q[3][1], rnd(), rnd(), rnd(), rnd(), p.cx, p.cy, p.d, p.start], i * 16);
        });
        vao = gl.createVertexArray();
        gl.bindVertexArray(vao);
        const buf = gl.createBuffer();
        gl.bindBuffer(gl.ARRAY_BUFFER, buf);
        gl.bufferData(gl.ARRAY_BUFFER, data, gl.STATIC_DRAW);
        for (let a = 0; a < 4; a++) {
            gl.enableVertexAttribArray(a);
            gl.vertexAttribPointer(a, 4, gl.FLOAT, false, 64, a * 16);
            gl.vertexAttribDivisor(a, 1);
        }
    }
    gl.viewport(0, 0, W, H);
}

const hitAt = (t, s, k) => t >= s ? Math.exp(-(t - s) * k) : 0;

function swordFrame(t) {
    const flash = SW.S.reduce((a, s, i) => a + hitAt(t, s, 16) * (i === 3 ? 0.55 : 0.3), 0) + hitAt(t, SW.T0, 7) * 1.1 + hitAt(t, SW.T2, 6) * 0.12;
    const ab = SW.S.reduce((a, s) => a + hitAt(t, s, 10) * 0.012, 0) + hitAt(t, SW.T0, 5) * 0.02;
    const dim = Math.min(1, t / 0.35) * (1 - smooth(SW.T0, SW.T0 + 0.2, t));
    const glow = t < SW.S[3] ? 0.9 : t < SW.T0 ? 0.9 + 2.2 * smooth(SW.S[3], SW.T0, t) * (0.85 + 0.15 * Math.sin(t * 40)) : 0.9;
    const lightAmt = t < SW.S[0] ? 0 : t < SW.T0 ? 0.35 + 1.0 * smooth(SW.S[0], SW.T0, t) : t < SW.T2 ? 1.35 * (1 - 0.35 * smooth(SW.T0, SW.T1, t)) : 0;

    gl.disable(gl.BLEND);
    gl.useProgram(light.prog);
    gl.uniform2f(light.u.uRes, W, H); gl.uniform2f(light.u.uC, CX, CY); gl.uniform1f(light.u.uT, t); gl.uniform1f(light.u.uLight, lightAmt);
    gl.drawArrays(gl.TRIANGLES, 0, 3);

    gl.enable(gl.BLEND);
    gl.blendFunc(gl.ONE, gl.ONE_MINUS_SRC_ALPHA);
    gl.useProgram(piece.prog);
    gl.activeTexture(gl.TEXTURE0); gl.bindTexture(gl.TEXTURE_2D, capTex);
    gl.uniform2f(piece.u.uRes, W, H); gl.uniform2f(piece.u.uC, CX, CY); gl.uniform1f(piece.u.uT, t); gl.uniform1i(piece.u.uMode, 0);
    gl.uniform1f(piece.u.uS, S); gl.uniform1i(piece.u.uTex, 0); gl.uniform1f(piece.u.uAb, ab); gl.uniform1f(piece.u.uDim, dim); gl.uniform1f(piece.u.uGlow, glow);
    gl.bindVertexArray(vao);
    gl.drawArraysInstanced(gl.TRIANGLES, 0, 6, count);

    const lines = new Float32Array(LINES.flat());
    gl.blendFunc(gl.ONE, gl.ONE);
    gl.useProgram(spark.prog);
    gl.uniform2f(spark.u.uRes, W, H); gl.uniform2f(spark.u.uC, CX, CY); gl.uniform1f(spark.u.uT, t); gl.uniform1f(spark.u.uS, S);
    gl.uniform4fv(spark.u.uLines, lines); gl.uniform1fv(spark.u.uStarts, SW.S);
    gl.drawArrays(gl.POINTS, 0, 2400 + 2600);

    // Strokes and flashes added on top; the vignette darkens through alpha.
    gl.blendFunc(gl.ONE, gl.ONE_MINUS_SRC_ALPHA);
    gl.useProgram(over.prog);
    gl.uniform2f(over.u.uRes, W, H); gl.uniform2f(over.u.uC, CX, CY); gl.uniform1f(over.u.uT, t); gl.uniform1f(over.u.uS, S);
    gl.uniform1f(over.u.uFlash, flash); gl.uniform1f(over.u.uGlint, smooth(0, SW.S[0], t) * (1 - smooth(SW.S[3], SW.T0, t)));
    gl.uniform4fv(over.u.uLines, lines); gl.uniform1fv(over.u.uStarts, SW.S);
    gl.drawArrays(gl.TRIANGLES, 0, 3);
}

function dustFrame(t) {
    gl.enable(gl.BLEND);
    gl.blendFunc(gl.ONE, gl.ONE_MINUS_SRC_ALPHA);
    gl.useProgram(piece.prog);
    gl.activeTexture(gl.TEXTURE0); gl.bindTexture(gl.TEXTURE_2D, capTex);
    gl.uniform2f(piece.u.uRes, W, H); gl.uniform2f(piece.u.uC, CX, CY); gl.uniform1f(piece.u.uT, dustTime(t)); gl.uniform1i(piece.u.uMode, 2);
    gl.uniform1f(piece.u.uS, S); gl.uniform1i(piece.u.uTex, 0); gl.uniform1f(piece.u.uAb, 0); gl.uniform1f(piece.u.uDim, 0); gl.uniform1f(piece.u.uGlow, 1);
    gl.bindVertexArray(vao);
    gl.drawArraysInstanced(gl.TRIANGLES, 0, 6, count);
}

function holeFrame(t) {
    const E = HOLE.E;
    const te = Math.min(t, E);
    const R = holeRadius(te);
    // The scene: what is left of the desktop and everything on its way in.
    gl.bindFramebuffer(gl.FRAMEBUFFER, fbo);
    gl.clearColor(0, 0, 0, 0);
    gl.clear(gl.COLOR_BUFFER_BIT);
    gl.enable(gl.BLEND);
    gl.blendFunc(gl.ONE, gl.ONE_MINUS_SRC_ALPHA);
    gl.useProgram(hole.prog);
    const u = hole.u;
    gl.uniform2f(u.uRes, W, H); gl.uniform2f(u.uC, CX, CY); gl.uniform1f(u.uT, te); gl.uniform1f(u.uR, R); gl.uniform1f(u.uS, S);
    gl.uniform1i(u.uHasWall, wallTex ? 1 : 0); gl.uniform4f(u.uWallX, ...wallX);
    gl.uniform1i(u.uCap, 0); gl.uniform1i(u.uWall, 1); gl.uniform1i(u.uTex, 2); gl.uniform1i(u.uGone, 3);
    gl.activeTexture(gl.TEXTURE0); gl.bindTexture(gl.TEXTURE_2D, capTex);
    gl.activeTexture(gl.TEXTURE1); gl.bindTexture(gl.TEXTURE_2D, wallTex || capTex);
    gl.activeTexture(gl.TEXTURE3); gl.bindTexture(gl.TEXTURE_2D, goneTex);
    gl.bindVertexArray(vao);
    gl.bindBuffer(gl.ARRAY_BUFFER, holeBuf);
    for (const o of HOLE.order) {
        if (!o.cells.length) continue;
        for (let a = 0; a < 4; a++) gl.vertexAttribPointer(a, 4, gl.FLOAT, false, 64, o.first * 64 + a * 16);
        gl.uniform1i(u.uKind, o.kind);
        gl.uniform1i(u.uMask, o.mask ? 1 : 0);
        gl.activeTexture(gl.TEXTURE2); gl.bindTexture(gl.TEXTURE_2D, o.tex ? winTex[o.tex] : capTex);
        gl.drawArraysInstanced(gl.TRIANGLES, 0, 6, o.cells.length);
    }
    gl.bindFramebuffer(gl.FRAMEBUFFER, null);

    // Through the lens.
    gl.disable(gl.BLEND);
    gl.useProgram(lens.prog);
    const l = lens.u;
    const born = smooth(0.45, 1.3, t);
    const diskAmt = born * (1 + 0.5 * smooth(HOLE.bgStart, E, t)) * (1 - smooth(0.3 * MAXR, 0.8 * MAXR, R)) * (1 - smooth(E + 0.1, E + 0.8, t));
    const ret = t < E + 1.15 ? -1 : Math.min(1, (t - E - 1.15) / 1.3);
    // The end: a point of light in the dark, a flash, the wave.
    const flash = hitAt(t, 0.42, 9) * 0.5 + (t > E + 1.0 && t < E + 1.15 ? smooth(E + 1.0, E + 1.15, t) * 1.5 : 0) + hitAt(t, E + 1.15, 7) * 1.5;
    const sparkAmt = (1 - smooth(0.0, 0.25, Math.abs(t - 0.38) - 0.05)) * 1.4 * (t < 1 ? 1 : 0) + (t > E + 0.7 && t < E + 1.15 ? smooth(E + 0.7, E + 1.15, t) * 3 : 0);
    gl.uniform2f(l.uRes, W, H); gl.uniform2f(l.uC, CX, CY); gl.uniform1f(l.uT, t); gl.uniform1f(l.uR, t > E + 0.8 ? 0 : R); gl.uniform1f(l.uS, S);
    gl.uniform1f(l.uDisk, diskAmt); gl.uniform1f(l.uStars, 0.8 * (1 - smooth(E - 0.6, E, t))); gl.uniform1f(l.uFlash, flash);
    gl.uniform1f(l.uRet, ret); gl.uniform1f(l.uMax, MAXR); gl.uniform1f(l.uSpark, sparkAmt);
    gl.uniform1i(l.uScene, 0); gl.uniform1i(l.uCap, 1);
    gl.activeTexture(gl.TEXTURE0); gl.bindTexture(gl.TEXTURE_2D, sceneTex);
    gl.activeTexture(gl.TEXTURE1); gl.bindTexture(gl.TEXTURE_2D, capTex);
    gl.drawArrays(gl.TRIANGLES, 0, 3);
}

function smooth(a, b, x) { const s = Math.min(1, Math.max(0, (x - a) / (b - a))); return s * s * (3 - 2 * s); }

const END = () => MODE === 0 ? SW.END : MODE === 1 ? HOLE.END : 6.1;
function frame(t) {
    gl.clearColor(0, 0, 0, 1);
    gl.clear(gl.COLOR_BUFFER_BIT);
    if (MODE === 0) swordFrame(t); else if (MODE === 1) holeFrame(t); else dustFrame(t);
}

function loop(now) {
    const t = (now - start) / 1000;
    if (t >= END()) {
        // Everything back in place: the screen as it was.
        if (MODE === 1) holeFrame(HOLE.END + 5); else frame(MODE === 0 ? 0 : 10);
        running = false;
        requestAnimationFrame(() => post({ action: 'done' }));
        return;
    }
    frame(t);
    requestAnimationFrame(loop);
}

function go() {
    if (running) return;
    running = true;
    start = performance.now();
    requestAnimationFrame(loop);
}

window.chrome?.webview?.addEventListener('message', e => {
    let d = e.data;
    if (typeof d === 'string') { try { d = JSON.parse(d); } catch { return; } }
    if (d && d.action === 'go') go();
});

(async () => {
    try {
        if (!gl) throw new Error('WebGL2 unavailable');
        await setup(await loadImage(query.get('src')));
        frame(0);
        // Two frames so the first one is really on screen before the host shows the window.
        requestAnimationFrame(() => requestAnimationFrame(() => post({ action: 'ready' })));
        if (!window.chrome?.webview) go(); // opened in a browser for testing
    } catch (err) {
        post({ action: 'error', error: String(err && err.message || err) });
        post({ action: 'done' });
    }
})();
