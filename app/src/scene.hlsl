// Draws one rectangle: a picture or a colour, with an optional shape, border, glow and colour changes.
cbuffer C : register(b0) {
  float4 place;   // centre and half size, in pixels
  float4 screen;  // output width, height, sin and cos of the turn
  float4 uv;      // where in the picture: x, y, width, height
  float4 tint;    // colour for plain fills; alpha is opacity
  float4 mode;    // plain colour, ignore transparency, premultiplied, has a shape
  float4 shape;   // kind, corner radius, border width, softness of the edge
  float4 bcol;    // border colour
  float4 gcol;    // glow colour and strength
  float4 glow;    // offset x, y, size, extra room drawn around the box
  float4 adj;     // brightness, contrast, colour, turn of the hue
  float4 key;     // green screen: colour and how close counts
  float4 key2;    // softness, spill removal, on, frame only
  float4 mask;    // centre and half size of the scene this sits in
  float4 mask2;   // its kind, corner radius, on, unused
};
Texture2D tex : register(t0);
SamplerState smp : register(s0);
struct V { float4 p : SV_Position; float2 l : TEXCOORD0; float2 w : TEXCOORD1; };

V vs(uint id : SV_VertexID) {
  V o;
  float2 c = float2(id & 1, id >> 1) * 2 - 1;
  o.l = c * (place.zw + glow.w);
  o.w = place.xy + float2(o.l.x * screen.w - o.l.y * screen.z, o.l.x * screen.z + o.l.y * screen.w);
  o.p = float4(o.w.x / screen.x * 2 - 1, 1 - o.w.y / screen.y * 2, 0, 1);
  return o;
}

// Distance to the edge in pixels, negative inside.
float edge(float2 p, float2 h, float kind, float r) {
  float2 a = abs(p);
  if (kind > 2.5) { // hexagon
    a /= h;
    return (max(a.x * 0.5 + a.y, a.x) - 1) * min(h.x, h.y) * 0.9;
  }
  if (kind > 1.5) { // squircle
    float2 q = a / h;
    q *= q;
    return (sqrt(sqrt(dot(q, q))) - 1) * min(h.x, h.y);
  }
  float2 q = a - h + r;
  return length(max(q, 0)) + min(max(q.x, q.y), 0) - r;
}

float4 ps(V i) : SV_Target {
  float4 c;
  if (mode.x > 0.5) {
    c = float4(tint.rgb, 1);
  } else {
    float2 at = i.l / place.zw * 0.5 + 0.5;
    c = tex.SampleLevel(smp, uv.xy + at * uv.zw, 0);
    if (mode.y > 0.5) c.a = 1;                    // screens and cameras are opaque
    if (mode.z > 0.5) c.rgb /= max(c.a, 0.004);   // web pages come premultiplied
  }
  if (key2.z > 0.5) {
    // Compare colour only, so shadows on the green screen don't matter.
    float2 k = float2(key.b - dot(key.rgb, float3(0.299, 0.587, 0.114)), key.r - dot(key.rgb, float3(0.299, 0.587, 0.114))) * float2(0.564, 0.713);
    float y = dot(c.rgb, float3(0.299, 0.587, 0.114));
    float2 v = float2(c.b - y, c.r - y) * float2(0.564, 0.713);
    float d = length(v - k) - key.a;
    c.a *= smoothstep(0, max(key2.x, 0.001), d);
    c.rgb = lerp(c.rgb, float3(y, y, y), saturate(1 - d / max(key2.y, 0.001)) * step(0.001, key2.y));
  }
  if (any(adj != float4(0, 1, 1, 0))) {
    if (adj.w != 0) { // turn the hue around the grey axis
      float s, t;
      sincos(adj.w, s, t);
      float3 g = float3(0.57735, 0.57735, 0.57735);
      c.rgb = c.rgb * t + cross(g, c.rgb) * s + g * dot(g, c.rgb) * (1 - t);
    }
    float y = dot(c.rgb, float3(0.2126, 0.7152, 0.0722));
    c.rgb = saturate((lerp(float3(y, y, y), c.rgb, adj.z) - 0.5) * adj.y + 0.5 + adj.x);
  }
  if (mode.w > 0.5) {
    float d = edge(i.l, place.zw, shape.x, shape.y);
    float in_ = shape.w > 0.5 ? smoothstep(0, -shape.w, d) : saturate(0.5 - d);
    if (key2.w > 0.5) c = 0;                      // only the border and glow of a scene in a scene
    if (shape.z > 0) {
      float b = saturate(d + shape.z + 0.5) * bcol.a;
      c = float4(lerp(c.rgb, bcol.rgb, b), max(c.a, b));
    }
    c.a *= in_;
    if (gcol.a > 0) {
      float g = saturate(1 - max(edge(i.l - glow.xy, place.zw, shape.x, shape.y), 0) / max(glow.z, 1));
      g = g * g * gcol.a * (1 - in_);
      float a = c.a + g * (1 - c.a);
      c = float4((c.rgb * c.a + gcol.rgb * g * (1 - c.a)) / max(a, 0.0001), a);
    }
  }
  if (mask2.z > 0.5) c.a *= saturate(0.5 - edge(i.w - mask.xy, mask.zw, mask2.x, mask2.y));
  c.a *= tint.a;
  return c;
}
