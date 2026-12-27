// Draws a picture made of pixels. Its colours are already multiplied by their alpha.
struct Look { mul: vec4f, add: vec4f }
struct Out { @builtin(position) pos: vec4f, @location(0) grad: vec3f }
@group(0) @binding(0) var picture: texture_2d<f32>;
@group(0) @binding(1) var how: sampler;
@group(0) @binding(2) var<uniform> look: Look;

@vertex fn vs(@location(0) pos: vec2f, @location(2) grad: vec3f) -> Out { return Out(vec4f(pos, 0, 1), grad); }

@fragment fn fs(v: Out) -> @location(0) vec4f {
  let c = textureSample(picture, how, v.grad.xy);
  if c.a <= 0.0 { return vec4f(0.0); }
  let rgb = clamp(c.rgb / c.a * look.mul.rgb + look.add.rgb, vec3f(0.0), vec3f(1.0));
  return vec4f(rgb * c.a, c.a) * look.mul.a;
}
