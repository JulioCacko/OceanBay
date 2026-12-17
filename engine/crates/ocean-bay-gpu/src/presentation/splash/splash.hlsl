// Copyright (C) 2026 the Kelvaroq contributors.
// SPDX-License-Identifier: GPL-3.0-or-later

// The launch window uses the approved Baylink alpha mask and OceanBay palette.
// Every output is premultiplied by alpha.

cbuffer Frame : register(b0)
{
    float4x4 model;
    float4x4 view_proj;
    float4 glow;        // xyz: centre (world), w: size
    float4 params;      // x: glow opacity, y: seconds
    float4 viewport;    // xy: pixels, z: positive corner cut or negative radius, w: border width (pixels)
    float4 card;        // xy: the sunset's centre on the card (0-1), zw: the accent bar on its top edge (pixels)
};

static const float PI = 3.14159265;

float3 linear_from_srgb(float3 c)
{
    return c <= 0.04045 ? c / 12.92 : pow((c + 0.055) / 1.055, 2.4);
}

float3 srgb_from_linear(float3 c)
{
    c = saturate(c);
    return c <= 0.0031308 ? c * 12.92 : 1.055 * pow(c, 1.0 / 2.4) - 0.055;
}

float3 hex(uint rgb)
{
    return linear_from_srgb(float3((rgb >> 16) & 255, (rgb >> 8) & 255, rgb & 255) / 255.0);
}

// three.js ACESFilmicToneMapping, exposure 0.95.
float3 aces(float3 color)
{
    color *= 0.95 / 0.6;
    float3 v = float3(0.59719, 0.07600, 0.02840) * color.r
             + float3(0.35458, 0.90834, 0.13383) * color.g
             + float3(0.04823, 0.01566, 0.83777) * color.b;
    float3 a = v * (v + 0.0245786) - 0.000090537;
    float3 b = v * (0.983729 * v + 0.4329510) + 0.238081;
    v = a / b;
    float3 o = float3(1.60475, -0.10208, -0.00327) * v.r
             + float3(-0.53108, 1.10813, -0.07276) * v.g
             + float3(-0.07367, -0.00605, 1.07602) * v.b;
    return saturate(o);
}

float hash(float2 p)
{
    return frac(sin(dot(p, float2(12.9898, 78.233))) * 43758.5453);
}

// ---------------------------------------------------------------- card

struct Plain
{
    float4 pos : SV_Position;
    float2 uv : TEXCOORD0;
};

Plain card_vs(uint id : SV_VertexID)
{
    Plain o;
    float2 uv = float2((id << 1) & 2, id & 2);
    o.pos = float4(uv * float2(2, -2) + float2(-1, 1), 0, 1);
    o.uv = uv;
    return o;
}

float4 card_ps(Plain i) : SV_Target
{
    float2 size = viewport.xy;
    float2 p = i.pos.xy;
    // The design's dialog: square, its top right corner cut at 45 degrees.
    float2 c = p - size * 0.5;
    float2 h = size * 0.5;
    float radius = max(-viewport.z, 0);
    float2 q = abs(c) - h + radius;
    float d = length(max(q, 0)) + min(max(q.x, q.y), 0) - radius;
    if (viewport.z > 0) d = max(d, (c.x - c.y - (h.x + h.y - viewport.z)) * 0.70710678);
    float alpha = saturate(0.5 - d);
    // The site's night: #060b17, lifted to #101c30 around the sunset.
    float2 k = card.xy * size;
    float far = length((p - k) / size.y);
    float3 col = lerp(float3(37, 26, 53) / 255, float3(16, 13, 28) / 255, smoothstep(0.0, 0.9, far));
    // A violet haze low on the right, a teal one low on the left.
    col += float3(120, 98, 172) / 255 * 0.16 * saturate(1 - length((p - float2(1.0, 1.1) * size) / size.y) * 1.3);
    col += float3(255, 184, 117) / 255 * 0.04 * saturate(1 - length((p - float2(0.0, 1.05) * size) / size.y) * 1.5);
    // The site's hairline round the card.
    float rim = saturate(d + viewport.w + 0.5);
    col = lerp(col, float3(240, 245, 250) / 255, 0.10 * rim);
    // The accent bar on the top edge, its right end cut (the design's tab).
    float tab = saturate(card.z - p.x - p.y + 0.5) * step(p.y, card.w);
    col = lerp(col, float3(255, 128, 173) / 255, tab);
    col += (hash(p) - 0.5) / 255;
    return float4(col * alpha, alpha);
}

// ---------------------------------------------------------------- glow

Plain glow_vs(uint id : SV_VertexID)
{
    static const float2 corner[6] = { float2(-1, -1), float2(-1, 1), float2(1, 1), float2(-1, -1), float2(1, 1), float2(1, -1) };
    Plain o;
    float2 c = corner[id];
    float3 w = glow.xyz + float3(c * glow.w * 0.5, 0);
    o.pos = mul(view_proj, float4(w, 1));
    o.uv = c;
    return o;
}

float4 glow_ps(Plain i) : SV_Target
{
    // The site's radial gradient (a canvas one: its stops interpolated
    // premultiplied): sunset pink 0.55, warm orange 0.18 at 35 %, clear at the edge.
    float r = saturate(length(i.uv));
    float4 a = float4(float3(255, 128, 173) / 255 * 0.55, 0.55);
    float4 b = float4(float3(255, 184, 117) / 255 * 0.18, 0.18);
    float4 g = r < 0.35 ? lerp(a, b, r / 0.35) : lerp(b, 0, (r - 0.35) / 0.65);
    float3 rgb = g.rgb / max(g.a, 1e-4);
    // Added as three.js adds a sprite: its colour tone mapped, by alpha.
    float3 col = srgb_from_linear(aces(linear_from_srgb(rgb)));
    return float4(col * g.a * params.x, 0);
}

// ---------------------------------------------------------------- mark

struct MarkIn
{
    float3 pos : POSITION;
    float3 normal : NORMAL;
    float material : TEXCOORD0;
};

struct MarkOut
{
    float4 pos : SV_Position;
    float3 world : TEXCOORD0;
    float3 normal : TEXCOORD1;
    float material : TEXCOORD2;
    float2 uv : TEXCOORD3;
};

MarkOut mark_vs(MarkIn i)
{
    MarkOut o;
    float4 w = mul(model, float4(i.pos, 1));
    o.world = w.xyz;
    o.normal = mul((float3x3)model, i.normal);
    o.pos = mul(view_proj, w);
    o.material = i.material;
    o.uv = i.pos.xy * float2(1, -1) / 3.6 + 0.5;
    return o;
}

Texture2D<float> logo_alpha : register(t0);
SamplerState logo_sampler : register(s0);

float4 mark_ps(MarkOut i) : SV_Target
{
    float alpha = logo_alpha.Sample(logo_sampler, i.uv);
    return float4(float3(255, 119, 184) / 255 * alpha, alpha);
}
