// Lays a finished layer over the one below it.
struct Look { opacity: f32, blend: u32 }
@group(0) @binding(0) var layer: texture_2d<f32>;
@group(0) @binding(1) var below: texture_2d<f32>;
@group(0) @binding(2) var<uniform> look: Look;

@vertex fn vs(@builtin(vertex_index) i: u32) -> @builtin(position) vec4f { return vec4f(f32(i & 1u) * 4.0 - 1.0, f32(i >> 1u) * 4.0 - 1.0, 0, 1); }

fn hard(b: vec3f, s: vec3f) -> vec3f { return select(1.0 - 2.0 * (1.0 - b) * (1.0 - s), 2.0 * b * s, s <= vec3f(0.5)); }

fn mixed(b: vec3f, s: vec3f) -> vec3f {
  switch look.blend {
    case 1u: { return b * s; }
    case 2u: { return b + s - b * s; }
    case 3u: { return hard(s, b); }
    case 4u: { return hard(b, s); }
    case 5u: { return min(b, s); }
    case 6u: { return max(b, s); }
    case 7u: { return min(b + s, vec3f(1.0)); }
    case 8u: { return max(b - s, vec3f(0.0)); }
    case 9u: { return abs(b - s); }
    default: { return s; }
  }
}

// Layers hold colours already multiplied by their alpha.
@fragment fn fs(@builtin(position) at: vec4f) -> @location(0) vec4f {
  let p = vec2i(at.xy);
  let s = textureLoad(layer, p, 0);
  if s.a <= 0.0 || look.blend == 0u { return s * look.opacity; }
  let b = textureLoad(below, p, 0);
  let cs = s.rgb / s.a;
  let cb = select(b.rgb / max(b.a, 1e-4), vec3f(0.0), b.a <= 0.0);
  return vec4f(mix(cs, mixed(cb, cs), b.a) * s.a, s.a) * look.opacity;
}
